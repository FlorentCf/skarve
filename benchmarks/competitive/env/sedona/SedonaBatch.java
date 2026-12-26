// Local Spark RDD with Sedona's RS_ZonalStats implementation. Recreate
// the broadcast at every call and read the complete TIFF once per task.
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import org.apache.sedona.common.raster.RasterAccessors;
import org.apache.sedona.common.raster.RasterBandAccessors;
import org.apache.sedona.common.raster.RasterBandEditors;
import org.apache.sedona.common.raster.RasterConstructors;
import org.apache.spark.SparkConf;
import org.apache.spark.api.java.JavaSparkContext;
import org.locationtech.jts.geom.Envelope;
import org.locationtech.jts.io.WKBReader;

public class SedonaBatch {
    private static List<Double> query(JavaSparkContext spark, Batch input) throws Exception {
        final boolean touch = input.touch;
        var shared = spark.broadcast(Files.readAllBytes(Path.of(input.raster)));
        try {
            return spark.parallelize(input.wkbs, spark.defaultParallelism()).mapPartitions(rows -> {
                var reader = new WKBReader();
                var grid = RasterConstructors.fromGeoTiff(shared.value());
                var sums = new ArrayList<Double>();
                try {
                    double missing = RasterBandAccessors.getBandNoDataValue(grid,1);
                    double dx = Math.abs(RasterAccessors.getScaleX(grid));
                    double dy = Math.abs(RasterAccessors.getScaleY(grid));
                    while (rows.hasNext()) {
                        var g = Batch.geometry(reader,rows.next());
                        // Sedona rasterizes to the extent of its first argument.
                        // Crop with a two-cell halo to bound intermediate arrays.
                        Envelope expanded = new Envelope(g.getEnvelopeInternal());
                        expanded.expandBy(2*dx,2*dy);
                        var extent = g.getFactory().toGeometry(expanded);
                        extent.setSRID(g.getSRID());
                        var crop = RasterBandEditors.crop(grid,missing,extent,false);
                        Double sum = RasterBandAccessors.getZonalStats(crop,g,1,"sum",touch,true,true);
                        sums.add(sum);
                    }
                } finally { grid.dispose(true); }
                return sums.iterator();
            }).collect();
        } finally { shared.destroy(); }
    }

    public static void main(String[] args) throws Exception {
        var conf = new SparkConf(false).setAppName("zonal-study").setMaster("local["+args[3]+"]")
            .set("spark.ui.enabled","false").set("spark.driver.host","127.0.0.1")
            .set("spark.driver.bindAddress","127.0.0.1").set("spark.local.dir",System.getProperty("java.io.tmpdir"));
        try (var spark = new JavaSparkContext(conf)) {
            spark.setLogLevel("WARN");
            Batch.listen(args,b -> query(spark,b));
        }
    }
}
