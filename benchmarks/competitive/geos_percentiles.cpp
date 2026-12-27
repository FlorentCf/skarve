// File-to-table inverse-CDF control. GEOS supplies the planar weights as floats.
// Sort valid samples once per feature. Parallelism is across polygons.
#include <algorithm>
#include <array>
#include <cmath>
#include <cstdint>
#include <limits>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>
#include <gdal_priv.h>
#include <ogrsf_frmts.h>
#include <geos_c.h>

namespace {
using Output = std::array<double, 4>;
using Emit = void (*)(const char*, const double*);
constexpr std::array<int, 4> ranks{25, 50, 75, 95};

struct Grid {
    GDALGeoTransform t;
    int width, height;
    struct Bounds {
        int x, y, cols, rows;
        size_t size() const { return size_t(cols) * rows; }
    };
    Bounds bounds(const OGREnvelope &e) const {
        auto ix = [&](double x) { return std::clamp((x-t.xorig)/t.xscale, 0., double(width)); };
        auto iy = [&](double y) { return std::clamp((y-t.yorig)/t.yscale, 0., double(height)); };
        int x = int(std::floor(ix(e.MinX))), y = int(std::floor(iy(e.MaxY)));
        return {x, y, int(std::ceil(ix(e.MaxX)))-x, int(std::ceil(iy(e.MinY)))-y};
    }
};

struct Row {
    std::string id;
    OGRFeatureUniquePtr feature;
    Grid::Bounds window;
    Output values;
};

void load(GDALRasterBand *band, Grid::Bounds b, GDALDataType type, void *target) {
    if (!band || band->RasterIO(GF_Read, b.x, b.y, b.cols, b.rows, target, b.cols, b.rows,
                               type, 0, 0, nullptr) != CE_None)
        throw std::runtime_error("Incomplete raster window");
}

struct Reducer {
    GEOSContextHandle_t ctx = GEOS_init_r();
    std::vector<float> coverage;
    std::vector<std::pair<double, float>> samples;
    ~Reducer() { if (ctx) GEOS_finish_r(ctx); }

    bool compute(Row &row, const Grid &grid, Grid::Bounds b, const std::vector<double> &data) {
        auto w = row.window;
        if (!w.size()) return true;
        if (!ctx || w.x < b.x || w.y < b.y || w.x+w.cols > b.x+b.cols || w.y+w.rows > b.y+b.rows)
            return false;
        coverage.assign(w.size(), 0);
        auto geom = row.feature->GetGeometryRef()->exportToGEOS(ctx);
        if (!geom) return false;
        auto t = grid.t;
        int ok = GEOSGridIntersectionFractions_r(ctx, geom,
            t.xorig + t.xscale*w.x, t.yorig + t.yscale*(w.y+w.rows),
            t.xorig + t.xscale*(w.x+w.cols), t.yorig + t.yscale*w.y,
            w.cols, w.rows, coverage.data());
        GEOSGeom_destroy_r(ctx, geom);
        if (ok != 1) return false;
        samples.clear();
        long double total = 0;
        for (int j=0; j<w.rows; ++j) {
            const size_t start = size_t(w.y-b.y+j)*b.cols + w.x-b.x;
            for (int i=0; i<w.cols; ++i) {
                double x = data[start+i];
                float f = coverage[size_t(j)*w.cols+i];
                if (f > 0 && std::isfinite(x)) {
                    samples.emplace_back(x,f);
                    total += f;
                }
            }
        }
        if (samples.empty()) return true;
        std::sort(samples.begin(),samples.end(),[](auto a, auto b) { return a.first < b.first; });
        size_t k = 0;
        long double mass = 0;
        for (auto [x, f] : samples) {
            mass += f;
            while (k < ranks.size() && 100*mass >= ranks[k]*total)
                row.values[k++] = x;
            if (k == ranks.size()) return true;
        }
        return false;
    }
};

int query(const char *raster, const char *zones, int cpus, Emit emit) {
    GDALDatasetUniquePtr image(GDALDataset::Open(raster, GDAL_OF_RASTER));
    GDALDatasetUniquePtr vectors(GDALDataset::Open(zones, GDAL_OF_VECTOR));
    Grid grid;
    if (!vectors || !image || image->GetRasterCount()!=1 || image->GetGeoTransform(grid.t)!=CE_None ||
        grid.t.xrot || grid.t.yrot || grid.t.xscale<=0 || grid.t.yscale>=0 || cpus<1) return 1;
    grid.width = image->GetRasterXSize();
    grid.height = image->GetRasterYSize();
    OGRLayer *layer = vectors->GetLayerByName("zones");
    auto crs = image->GetSpatialRef();
    if (!layer || !crs || !layer->GetSpatialRef() || !crs->IsSame(layer->GetSpatialRef())) return 2;
    OGREnvelope union_box;
    if (layer->GetExtent(&union_box, true) != OGRERR_NONE) return 3;
    auto b = grid.bounds(union_box);
    auto band = image->GetRasterBand(1);
    std::vector<double> data(b.size());
    const double missing = std::numeric_limits<double>::quiet_NaN();
    if (b.size()) {
        load(band, b, GDT_Float64, data.data());
        if (!(band->GetMaskFlags() & GMF_ALL_VALID)) {
            std::vector<uint8_t> mask(b.size());
            load(band->GetMaskBand(), b, GDT_Byte, mask.data());
            for (size_t i=0; i<data.size(); ++i) if (!mask[i]) data[i] = missing;
        }
    }
    const int key = layer->GetLayerDefn()->GetFieldIndex("zone_id");
    if (key < 0) return 4;
    layer->ResetReading();
    CPLErrorReset();
    std::vector<Row> rows;
    while (auto feature = OGRFeatureUniquePtr(layer->GetNextFeature())) {
        auto geom = feature->GetGeometryRef();
        if (!geom || geom->IsEmpty() || !feature->IsFieldSetAndNotNull(key)) return 4;
        OGREnvelope box;
        geom->getEnvelope(&box);
        Output values;
        values.fill(missing);
        rows.push_back({feature->GetFieldAsString(key), std::move(feature), grid.bounds(box), values});
    }
    if (rows.empty() || CPLGetLastErrorType() >= CE_Failure) return 4;
    int failed = 0;
    #pragma omp parallel num_threads(cpus) reduction(|:failed)
    {
        Reducer reducer;
        #pragma omp for schedule(dynamic)
        for (size_t i=0; i<rows.size(); ++i) {
            try {
                if (!reducer.compute(rows[i], grid, b, data)) failed = 1;
            } catch (...) { failed = 1; }
        }
    }
    if (failed) return 5;
    for (const auto &row : rows) emit(row.id.c_str(), row.values.data());
    return 0;
}
} // namespace

extern "C" void grid_init() { GDALAllRegister(); }
extern "C" int grid_percentiles(const char *raster, const char *zones, int cpus, Emit emit) {
    try { return query(raster, zones, cpus, emit); }
    catch (...) { return 6; }
}
