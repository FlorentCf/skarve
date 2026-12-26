// Read only the fixed XY GeoPackage inputs. Keep process startup and JSON
// serialization outside the method timer, as for the GeoTrellis adapter.
import com.fasterxml.jackson.databind.ObjectMapper;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.lang.management.ManagementFactory;
import java.nio.file.Files;
import java.nio.file.Path;
import java.sql.DriverManager;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Map;
import java.util.Set;
import org.locationtech.jts.geom.Geometry;
import org.locationtech.jts.io.WKBReader;

final class Batch {
    final List<String> ids = new ArrayList<>();
    final List<byte[]> wkbs = new ArrayList<>();
    final String raster;
    final boolean touch;
    static final ObjectMapper json = new ObjectMapper();
    static final com.sun.management.OperatingSystemMXBean os =
        (com.sun.management.OperatingSystemMXBean) ManagementFactory.getOperatingSystemMXBean();

    private Batch(String raster, String zones, boolean touch) throws Exception {
        this.raster = raster;
        this.touch = touch;
        try (var db = DriverManager.getConnection("jdbc:sqlite:file:" + zones + "?mode=ro");
             var s = db.createStatement();
             var rows = s.executeQuery("SELECT zone_id,geom FROM zones ORDER BY fid")) {
            while (rows.next()) {
                byte[] b = rows.getBytes(2);
                if (b.length < 13 || b[0] != 71 || b[1] != 80 || b[2] != 0 || (b[3] & 0xf0) != 0)
                    throw new IllegalArgumentException("Invalid GeoPackage header");
                int size = switch ((b[3] >> 1) & 7) {
                    case 0 -> 8;
                    case 1 -> 40;
                    default -> throw new IllegalArgumentException("Expected XY data");
                };
                ids.add(rows.getString(1));
                wkbs.add(Arrays.copyOfRange(b, size, b.length));
            }
        }
    }

    static Geometry geometry(WKBReader reader, byte[] wkb) throws Exception {
        Geometry g = reader.read(wkb);
        // Both frozen label-map inputs are EPSG:4326.
        g.setSRID(4326);
        return g;
    }

    private static long metric(String file, String key) throws Exception {
        try (var lines = Files.lines(Path.of("/proc/self/" + file))) {
            return Long.parseLong(lines.filter(line -> line.startsWith(key + ":"))
                    .findFirst().orElseThrow().split("\\s+")[1]);
        }
    }
    private static long openInputs(String[] args) throws Exception {
        Set<Path> paths = Set.of(Path.of(args[1]).toRealPath(),Path.of(args[2]).toRealPath());
        int count = 0;
        try (var fds = Files.list(Path.of("/proc/self/fd"))) {
            for (Path fd: fds.toList()) {
                try { if (paths.contains(Files.readSymbolicLink(fd))) count++; }
                catch (java.nio.file.NoSuchFileException ignored) { }
            }
        }
        return count;
    }

    interface Operator {
        List<Double> query(Batch input) throws Exception;
    }

    private static Map<String,Object> run(String[] args, Operator op) throws Exception {
        long logical = metric("io","rchar");
        long physical = metric("io","read_bytes");
        long cpu = os.getProcessCpuTime();
        long start = System.nanoTime();
        Batch input = new Batch(args[1],args[2],args[0].equals("touch"));
        List<Double> sums = op.query(input);
        long end = System.nanoTime();
        long used = os.getProcessCpuTime() - cpu;
        if (sums.size() != input.ids.size()) throw new IllegalArgumentException("Short result");
        for (Double d: sums) {
            if (d != null && !Double.isFinite(d)) throw new IllegalStateException("Nonfinite sum");
        }
        return Map.of("ok",true, "ms",(end-start)/1e6, "cpu_ms",used/1e6,
                      "logical_read",metric("io","rchar")-logical, "physical_read",metric("io","read_bytes")-physical,
                      "rss_mib",metric("status","VmHWM")/1024., "open_inputs_after",openInputs(args),
                      "query_ms",List.of(), "table",Map.of("ids",input.ids,"columns",List.of(sums)));
    }

    static void listen(String[] args, Operator op) throws Exception {
        Class.forName("org.sqlite.JDBC");
        try (var in = new BufferedReader(new InputStreamReader(System.in))) {
            while (in.readLine() != null) {
                try {
                    System.out.println(json.writeValueAsString(run(args,op)));
                } catch (Exception e) {
                    e.printStackTrace(System.err);
                    String message = e.toString().replace("\0","");
                    System.out.println(json.writeValueAsString(Map.of("ok",false,"error",
                            message.substring(0,Math.min(message.length(),240)))));
                }
            }
        }
    }
}
