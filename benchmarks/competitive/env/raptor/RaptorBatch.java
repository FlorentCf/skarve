// Raptor's public small-workload path reads a local TIFF once per call.
// The two frozen label grids are Float32 in EPSG:4326 with -99999 NoData.
import edu.ucr.cs.bdlab.beast.common.BeastOptions;
import edu.ucr.cs.bdlab.raptor.GeoTiffReader;
import edu.ucr.cs.bdlab.raptor.IRasterReader;
import edu.ucr.cs.bdlab.raptor.RaptorJoin;
import java.util.Arrays;
import java.util.List;
import org.apache.hadoop.conf.Configuration;
import org.apache.hadoop.fs.FileSystem;
import org.locationtech.jts.geom.Geometry;
import org.locationtech.jts.io.WKBReader;

public class RaptorBatch {
    private static List<Double> query(Batch input) throws Exception {
        if (input.touch) throw new IllegalArgumentException("Only center sums");
        Geometry[] geoms = new Geometry[input.wkbs.size()];
        WKBReader reader = new WKBReader();
        for (int i=0; i<geoms.length; i++) geoms[i] = Batch.geometry(reader,input.wkbs.get(i));
        var opts = new BeastOptions().setInt("RasterFile.OverrideSRID",4326).setInt("fillvalue",-99999);
        var raster = new GeoTiffReader<Float>();
        raster.initialize(FileSystem.getLocal(new Configuration()),input.raster,"0",opts);
        try {
            @SuppressWarnings("unchecked")
            IRasterReader<Float>[] grids = new IRasterReader[]{raster};
            var hits = RaptorJoin.raptorJoinLocalJ(grids,geoms);
            double[] values = new double[geoms.length];
            // The local iterator includes NoData. Apply the source sentinel explicitly.
            while (hits.hasNext()) {
                var cell = hits.next();
                float value = cell.m();
                if (value != -99999.0f) values[Math.toIntExact(cell.featureID())] += value;
            }
            return Arrays.stream(values).boxed().toList();
        } finally { raster.close(); }
    }

    public static void main(String[] args) throws Exception {
        Batch.listen(args,RaptorBatch::query);
    }
}
