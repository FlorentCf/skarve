// Local GeoTrellis Raster, no Spark. Each call opens both files and computes
// a full set of polygonal sums. No geometric or value cache survives a call.
import geotrellis.raster._
import geotrellis.raster.io.geotiff.SinglebandGeoTiff
import geotrellis.raster.rasterize.Rasterizer
import geotrellis.raster.rasterize.FractionCallback
import geotrellis.raster.rasterize.polygon.FractionalRasterizer
import geotrellis.raster.summary.polygonal.PolygonalSummary
import geotrellis.raster.summary.polygonal.visitors.SumVisitor
import geotrellis.raster.summary.types.SumValue
import _root_.io.circe.Json
import java.lang.management.ManagementFactory
import java.nio.file.{Files,NoSuchFileException,Path}
import java.sql.DriverManager
import java.util.stream.IntStream
import org.locationtech.jts.geom.{Geometry,MultiPolygon,Polygon}
import org.locationtech.jts.io.WKBReader
import scala.io.{Source,StdIn}
import scala.util.Using
import scala.util.control.NonFatal

object GeoTile {
  private val os = ManagementFactory.getOperatingSystemMXBean
    .asInstanceOf[com.sun.management.OperatingSystemMXBean]

  private def metric(file: String, key: String): Long =
    Using.resource(Source.fromFile(file)) { source =>
      source.getLines().find(_.startsWith(key + ":")).get.split("\\s+")(1).toLong
    }

  private def openInputs(paths: Array[String]): Long = {
    val files = paths.map(p => Path.of(p).toRealPath()).toSet
    Using.resource(Files.list(Path.of("/proc/self/fd"))) { entries =>
      entries.filter { p =>
        try files.contains(Files.readSymbolicLink(p))
        catch { case _: NoSuchFileException => false }
      }.count()
    }
  }

  // The locked inputs have one ordinary XY geometry column. Strip only
  // the GeoPackageBinary header including its optional envelope.
  private def zones(path: String): Array[(String, Geometry)] = {
    val reader = new WKBReader()
    val result = Array.newBuilder[(String,Geometry)]
    Using.resource(DriverManager.getConnection("jdbc:sqlite:file:" + path + "?mode=ro")) { db =>
      Using.resource(db.createStatement()) { statement =>
        Using.resource(statement.executeQuery("SELECT zone_id,geom FROM zones ORDER BY fid")) { rows =>
          while (rows.next()) {
            val b = rows.getBytes(2)
            require(b.length >= 13 && b(0) == 71 && b(1) == 80 && b(2) == 0 && (b(3) & 0xf0) == 0)
            val bytes = ((b(3) >> 1) & 7) match {
              case 0 => 8
              case 1 => 40
              case _ => throw new IllegalArgumentException("Expected 2D envelope")
            }
            result += ((rows.getString(1), reader.read(b.drop(bytes))))
          }
        }
      }
    }
    result.result()
  }

  private def fractional(raster: Raster[Tile], shape: Geometry): Double = {
    val tile = raster.tile
    val layout = RasterExtent(raster.extent, tile.cols, tile.rows)
    var sum = 0.0
    val visitor = new FractionCallback {
      def callback(col: Int, row: Int, fraction: Double): Unit = {
        if (col >= 0 && row >= 0 && col < tile.cols && row < tile.rows) {
          val v = tile.getDouble(col,row)
          if (isData(v)) sum += v * fraction
        }
      }
    }
    shape match {
      case p: Polygon => FractionalRasterizer.foreachCellByPolygon(p, layout)(visitor)
      case m: MultiPolygon => FractionalRasterizer.foreachCellByMultiPolygon(m, layout)(visitor)
      case _ => throw new IllegalArgumentException("Expected a polygon or a multipolygon")
    }
    sum
  }

  private def apply(rule: String, grid: String, vector: String): (Array[String], Array[Double]) = {
    val image = SinglebandGeoTiff(grid)
    val raster: Raster[Tile] = Raster(image.tile.toArrayTile(), image.extent)
    val batch = zones(vector)
    val options = rule match {
      case "center" => Some(Rasterizer.Options(includePartial = true, sampleType = PixelIsPoint))
      case "touch" => Some(PolygonalSummary.DefaultOptions)
      case "fractional" => None
      case _ => throw new IllegalArgumentException("Unexpected rule")
    }
    val sums = new Array[Double](batch.length)
    IntStream.range(0,batch.length).parallel().forEach { i =>
      sums(i) = options match {
        case None => fractional(raster, batch(i)._2)
        case Some(settings) =>
          val visitor = new SumVisitor.TileSumVisitor
          val result = PolygonalSummary[Raster[Tile],SumValue](raster, batch(i)._2, visitor, settings)
          result.toOption.flatMap(_.toOption).getOrElse(0.0)
      }
    }
    (batch.map(_._1), sums)
  }

  private def observe(args: Array[String]): Json = {
    val logical = metric("/proc/self/io","rchar")
    val physical = metric("/proc/self/io","read_bytes")
    val cpu = os.getProcessCpuTime()
    val start = System.nanoTime()
    val (ids, values) = apply(args(0),args(1),args(2))
    val elapsed = System.nanoTime() - start
    val used = os.getProcessCpuTime() - cpu
    require(values.forall(_.isFinite))
    Json.obj(
      "ok" -> Json.True,
      "ms" -> Json.fromDoubleOrNull(elapsed / 1e6),
      "cpu_ms" -> Json.fromDoubleOrNull(used / 1e6),
      "logical_read" -> Json.fromLong(metric("/proc/self/io","rchar")-logical),
      "physical_read" -> Json.fromLong(metric("/proc/self/io","read_bytes")-physical),
      "rss_mib" -> Json.fromDoubleOrNull(metric("/proc/self/status","VmHWM") / 1024.0),
      "open_inputs_after" -> Json.fromLong(openInputs(args.tail)),
      "query_ms" -> Json.arr(),
      "table" -> Json.obj(
        "ids" -> Json.fromValues(ids.iterator.map(Json.fromString).toSeq),
        "columns" -> Json.arr(Json.fromValues(values.iterator.map(Json.fromDoubleOrNull).toSeq))
      )
    )
  }

  def main(args: Array[String]): Unit = {
    Class.forName("org.sqlite.JDBC")
    while (StdIn.readLine() != null) {
      val answer = try observe(args) catch {
        case NonFatal(e) => Json.obj("ok" -> Json.False, "error" -> Json.fromString(e.toString.take(250)))
      }
      println(answer.noSpaces)
      Console.flush()
    }
  }
}
