// Standalone sum-only comparison using public GDAL and GEOS APIs. Each call
// reopens both files, shares a single union-window read, and parallelizes
// independent polygon coverage calculations. No Skarve code or data structures.
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <stdexcept>
#include <string>
#include <vector>
#include <gdal_priv.h>
#include <ogrsf_frmts.h>
#include <geos_c.h>

namespace {
struct Window {
    int left, top, right, bottom;
    int width() const { return right - left; }
    int height() const { return bottom - top; }
    bool empty() const { return width() <= 0 || height() <= 0; }
    size_t cells() const { return size_t(width()) * height(); }
};

struct Zone {
    std::string id;
    OGRFeatureUniquePtr feature;
    Window window;
    double sum = 0;
};

Window bounds(const OGREnvelope &e, const GDALGeoTransform &t, int cols, int rows) {
    auto lo = [](double i, int n) { return int(std::clamp(std::floor(i)-1, 0., double(n))); };
    auto hi = [](double i, int n) { return int(std::clamp(std::ceil(i)+1, 0., double(n))); };
    return {lo((e.MinX-t.xorig)/t.xscale, cols), lo((e.MaxY-t.yorig)/t.yscale, rows),
            hi((e.MaxX-t.xorig)/t.xscale, cols), hi((e.MinY-t.yorig)/t.yscale, rows)};
}

void read(GDALRasterBand *band, const Window &area, GDALDataType type, void *target) {
    if (!band || band->RasterIO(GF_Read, area.left, area.top, area.width(), area.height(),
                               target, area.width(), area.height(), type, 0, 0, nullptr) != CE_None)
        throw std::runtime_error("Incomplete raster window");
}

int calculate(const char *raster, const char *polygons, int threads, void (*emit)(const char*, double)) {
    GDALDatasetUniquePtr image(GDALDataset::Open(raster, GDAL_OF_RASTER));
    GDALDatasetUniquePtr db(GDALDataset::Open(polygons, GDAL_OF_VECTOR));
    GDALGeoTransform t;
    if (!db || !image || image->GetRasterCount()!=1 || image->GetGeoTransform(t)!=CE_None ||
        t.xrot!=0 || t.yrot!=0 || !(t.xscale>0 && t.yscale<0)) return 1;
    auto layer = db->GetLayerByName("zones");
    auto crs = image->GetSpatialRef();
    if (!layer || !crs || !layer->GetSpatialRef() || !crs->IsSame(layer->GetSpatialRef())) return 2;
    const int key = layer->GetLayerDefn()->GetFieldIndex("zone_id");
    if (key < 0) return 3;
    const int cols = image->GetRasterXSize(), rows = image->GetRasterYSize();
    Window area{cols, rows, 0, 0};
    std::vector<Zone> batch;
    CPLErrorReset();
    while (auto row = OGRFeatureUniquePtr(layer->GetNextFeature())) {
        const auto geom = row->GetGeometryRef();
        if (!geom || geom->IsEmpty() || !row->IsFieldSetAndNotNull(key)) return 3;
        OGREnvelope envelope;
        geom->getEnvelope(&envelope);
        auto part = bounds(envelope,t,cols,rows);
        if (!part.empty()) {
            area.left = std::min(area.left, part.left);
            area.top = std::min(area.top, part.top);
            area.right = std::max(area.right, part.right);
            area.bottom = std::max(area.bottom, part.bottom);
        }
        batch.push_back({row->GetFieldAsString(key), std::move(row), part});
    }
    if (batch.empty() || CPLGetLastErrorType() >= CE_Failure) return 4;
    if (!area.empty()) {
        auto band = image->GetRasterBand(1);
        std::vector<double> data(area.cells());
        read(band, area, GDT_Float64, data.data());
        if (!(band->GetMaskFlags() & GMF_ALL_VALID)) {
            std::vector<uint8_t> mask(area.cells());
            read(band->GetMaskBand(), area, GDT_Byte, mask.data());
            for (size_t i=0; i<data.size(); ++i) if (!mask[i]) data[i] = 0;
        }
        int failed = 0;
        #pragma omp parallel num_threads(threads) reduction(|:failed)
        {
            auto ctx = GEOS_init_r();
            std::vector<float> fractions;
            #pragma omp for schedule(dynamic)
            for (size_t i=0; i<batch.size(); ++i) {
                auto &zone = batch[i];
                auto w = zone.window;
                if (w.empty()) continue;
                try {
                    fractions.assign(w.cells(),0);
                    auto g = ctx ? zone.feature->GetGeometryRef()->exportToGEOS(ctx) : nullptr;
                    if (!g) { failed = 1; continue; }
                    int ok = GEOSGridIntersectionFractions_r(ctx, g, t.xorig+w.left*t.xscale,
                                t.yorig+w.bottom*t.yscale, t.xorig+w.right*t.xscale,
                                t.yorig+w.top*t.yscale, w.width(), w.height(), fractions.data());
                    GEOSGeom_destroy_r(ctx,g);
                    if (ok!=1) { failed = 1; continue; }
                    double total = 0;
                    size_t p = 0;
                    for (int y=w.top; y<w.bottom; ++y) {
                        auto offset = size_t(y-area.top)*area.width() + (w.left-area.left);
                        for (int x=0; x<w.width(); ++x) total += data[offset+x]*fractions[p++];
                    }
                    zone.sum = total;
                } catch (...) { failed = 1; }
            }
            if (ctx) GEOS_finish_r(ctx);
        }
        if (failed) return 5;
    }
    for (const auto &zone: batch) emit(zone.id.c_str(), zone.sum);
    return 0;
}
} // namespace

extern "C" void grid_init() { GDALAllRegister(); }
extern "C" int grid_sums(const char *raster, const char *zones, int cpus, void (*emit)(const char*,double)) {
    try {
        return calculate(raster,zones,cpus,emit);
    } catch (...) { return 6; }
}
