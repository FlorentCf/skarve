export type Position = [number, number];
export type Geometry = { type: 'Polygon'; coordinates: Position[][] } | { type: 'MultiPolygon'; coordinates: Position[][][] } | { type: 'WKB'; hex: string } | { type: 'WKB'; base64: string } | Uint8Array;
export interface Grid { width: number; height: number; transform: [number,number,number,number,number,number]; crs: string }
export interface Band { values: (number|null)[]; valid?: boolean[]; nodata?: number|null; scale?: number; offset?: number; unit?: string }
export interface Raster { grid: Grid; bands: Band[] }
export interface CallOptions { signal?: AbortSignal }
export type BulkPolicy = 'strict_selected_v1'|'ordered_nonnegative_sum_v1';
export interface BulkBand { id?:number; values:Float32Array|Float64Array; nodata?:number; validity?:Uint8Array; validityKind?:'bytes'|'bits'; validityOffset?:number; byteOffset?:number; byteStride?:number; cellCount?:number }
export interface BulkWindow { bands:BulkBand[]; selection?:Uint32Array|BigUint64Array|{spans:BigUint64Array} }
export interface BulkOptions extends CallOptions { policy?:BulkPolicy; reducers?:('sum'|'min'|'max'|'mean')[]; maxPayloadBytes?:number; maxContributions?:number }
export interface BulkBandResult { id:number; has_values:boolean; sum?:number; min?:number|null; max?:number|null; mean?:number|null; valid_count:number; excluded_mask:number; excluded_nodata:number; excluded_nonfinite:number; excluded_negative:number }
export interface BulkResult { bands:BulkBandResult[]; metadata:{abi_version:number;policy:BulkPolicy;copied_bytes:number;binding_allocation_bytes:number;binding_reserved_bytes:number;window_count:number;band_count:number;payload_bytes:number;selection_bytes:number;result_bytes:number;native_owned_bytes:number;validation_ns:number;reduction_ns:number;binding_timing_ms:Record<string,number>;[key:string]:unknown} }
export const BULK_ABI_VERSION: 1;
export const BULK_LIMITS: Readonly<{bands:number;windows:number;payloadBytes:number;contributions:number;globalOwnedBytes:number}>;
export function bulkMemoryStats():{owned_bytes:number;limit_bytes:number};
export type Statistic = 'sum'|'support'|'mean'|'min'|'max'|'count'|'histogram'|'weighted_sum'|'weight_sum'|'weighted_mean'|'variance'|'stddev'|'weighted_variance'|'weighted_stddev'|'categories'|'majority'|'variety'|'median'|'quantiles'|'weighted_median'|'weighted_quantiles';
export type ExecutionBackend = 'native'|'exactextract'|'auto';
export type Backend = ExecutionBackend|'direct'|'row_blocks'|'hierarchy'|'cumulative_full'|'cumulative_blocked'|'persistent_flat'|'persistent_hierarchy';
export type NumericalPolicy = 'native_grid_planar_fractional'|'exactextract_fractional_v030'|'exactextract_rasterio_v030';
export interface BackendSelection {
  backend?:ExecutionBackend;
  numerical_policy?:NumericalPolicy;
  accepted_policies?:NumericalPolicy[];
  execution_envelope?:'embedded_cooperative'|'process_isolated';
  backend_options?:{strategy?:'raster-sequential'|'feature-sequential';max_cells_in_memory?:number;window_bytes?:number;output_bytes?:number;max_windows?:number;decoded_bytes?:number};
}
export interface BackendProvenance {selected_backend:'native'|'exactextract';requested_backend:'native'|'exactextract'|'auto';numerical_policy:NumericalPolicy;upstream_version?:string|null;source_interpretation?:string;[key:string]:unknown}
export interface MeasureOptions extends CallOptions, Omit<BackendSelection,'backend'> { crs?: string; reproject?: boolean; bands?: number[]; strategy?: 'direct'|'scanline'; backend?:Backend; statistics?: Statistic[]; histogram_edges?: number[]; weight_band?: number; category_values?:number[]; quantiles?:number[]; quantile_max_samples?:number }
/** Zone coordinates default to the source CRS; pass crs with reproject: true to explicitly reproject. */
export interface CarveOptions extends Omit<MeasureOptions,'backend'> { zone:Geometry; metrics?:Statistic[];backend?:ExecutionBackend }
export interface CarvePartialOptions extends Omit<CarveOptions,'backend'> { shardWindow?:[number,number,number,number]; /** Name of the dataset. Required when workers read separate copies of one raster. */ dataset_id?:string }
export interface MemoryBandDescriptor { values:RawScalarValues; mask?:Uint8Array|null; nodata?:number|null; scale?:number; offset?:number; unit?:string|null; description?:string }
export interface MemoryRasterDescriptor { width:number; height:number; transform:[number,number,number,number,number,number]; crs:string; bands:MemoryBandDescriptor[]; allowRotated?:boolean }
/** One entry per zone, slice and band. `variance`, `stddev` and `median` are null unless requested; other statistics have no column and are refused. */
export interface CleaveColumnsResult { rows:number; info:Record<string,unknown>; columns:{ zone_id:string[]; slice_id:string[]; band:number[]; status:string[]; fractional_sum:number[]; covered_cell_equivalents:number[]; selected_cell_equivalents:number[]; valid_cell_count:number[]; coverage_weighted_mean:(number|null)[]; min:(number|null)[]; max:(number|null)[]; variance:(number|null)[]; stddev:(number|null)[]; median:(number|null)[] } }
export interface SourceSpec { location?:string; locations?:string[]; format?:'geotiff'|'netcdf'|'skv'|'zarr'|'mosaic'|'stack'; variable?:string; overview?:number; bands?:number[]; use_summaries?:boolean; allow_rotated?:boolean; crs?:string; longitude_shift?:-360|0|360; identity?:{sha256:string;byte_length:number;policy:'verify'|'trusted_manifest';etag?:string}; http?:{headers?:Record<string,string>;header_env?:Record<string,string>;max_requests?:number;max_download_bytes?:number;max_range_bytes?:number;timeout_seconds?:number;allow_http?:boolean;cache_bytes?:number;metadata_prefetch_bytes?:number;coalesce_gap_bytes?:number;small_read_page_bytes?:number;boundary_read_ahead?:boolean;max_concurrency?:number;fused_open?:boolean;retries?:number;redirects?:number;require_strong_etag?:boolean;assume_immutable?:boolean;header_cache?:Uint8Array|string|URL;headerCache?:Uint8Array|string|URL;header_cache_base64?:string;header_cache_path?:string} }
/** A path such as `tiles/*.tif` stands for all files that match, which together are one raster, like `mosaic(files)`. */
export type ZonalRasterSingle = string | URL | SourceSpec | Source | MemoryRasterDescriptor;
/** One raster, or several of them in a list or by name. A list in a list holds the files of a mosaic. */
export type ZonalRasterInput = ZonalRasterSingle | (ZonalRasterSingle | (string | URL)[])[] | { [name: string]: ZonalRasterSingle | (string | URL)[] };
/** The path or address of a file (GeoJSON, GeoPackage, shapefile, FlatGeobuf, GeoParquet or WKB, also in a ZIP file),
 * GeoJSON objects, WKB, or a list of these. */
export type ZonalZonesInput = string | URL | Geometry | Record<string, unknown> | Iterable<Geometry | Record<string, unknown> | Uint8Array | null>;
export type ZonalWeightsArray = Omit<MemoryRasterDescriptor, 'width' | 'height' | 'transform' | 'crs'> & Partial<MemoryRasterDescriptor>;
export interface ZonalStatsOptions extends CallOptions {
  /** Numbers of bands, counted from 1. All by default. */
  bands?: number | number[] | Record<string, number | number[]>;
  /** The number of a band, the area of the pixels on the ground, or another raster. What typed arrays do not say is as in the raster. */
  weights?: number | 'area' | ZonalRasterSingle | ZonalWeightsArray;
  /** Number of the band with the weights in another raster, if that has several. */
  weightsBand?: number;
  /** Values that mark missing pixels, besides those that the raster names. */
  nodata?: number | Iterable<number>;
  /** CRS of the zones, if they do not say it. */
  crs?: string;
  /** CRS of the rasters, if they do not say it. */
  rasterCrs?: string;
  /** Allow to move zones to the CRS of the raster. */
  reproject?: boolean;
  /** What to do about zones whose area is not clear. */
  invalid?: 'error' | 'null' | 'repair';
  /** Properties of the zones to put before the statistics, or `true` for all. */
  include?: string | string[] | boolean;
  /** The layer of a file with zones that has several. The first by default. */
  layer?: string;
  /** The form of the result, or the path of a file to write that ends in .csv, .json, .jsonl, .ndjson or .geojson. */
  output?: 'records' | 'columns' | 'geojson' | string | URL;
  /** All cores by default. */
  threads?: number;
}
/** Those of the function `zonalStats`, which opens a session of its own. */
export type ZonalStatsCallOptions = ZonalStatsOptions & { library?: string };
export interface ZonalColumnsResult {
  rows: number;
  /** Statistics are a `Float64Array`, in which NaN marks a missing value. */
  columns: Record<string, Float64Array | unknown[]>;
  /** Zones that touch the raster. */
  touching: number;
  /** Zones that are not valid and have no values. */
  invalid: number;
  /** Position and fault of the first of them. */
  faults: [number, string][];
}
export interface ZonalFeatureCollection {
  type: 'FeatureCollection';
  /** Only if the coordinates are not longitudes and latitudes. */
  crs?: { type: 'name'; properties: { name: string } };
  features: Array<{ type: 'Feature'; geometry: Record<string, unknown> | null; properties: Record<string, unknown> }>;
}
/** Experimental SKV v0 compilation. Bounds are validated by the native engine. */
export interface CompileOptions extends CallOptions { chunk_edge?:64|128|256|'auto';band_group?:number;codec?:'deflate'|'none';predictor?:'auto'|'none'|'byte_delta_v1';payload_layout?:'band'|'row_group_v1';compression_level?:number;summaries?:boolean;working_bytes?:number;max_output_bytes?:number }
/** Exactly ordered center-mask selections; run ends are exclusive. No geometry or overview inference. */
export type OrderedSourceWindow = {window:[number,number,number,number]} & ({indexes:number[];runs?:never}|{runs:[number,number][];indexes?:never});
export interface OrderedSourceRequest { polygons:{id:string;windows:OrderedSourceWindow[]}[];bands?:number[];nodata?:(number|null)[];budget?:{working_bytes?:number;planning_bytes?:number;max_read_calls?:number;max_contributions?:number;read_materialized_bytes?:number} }
export interface OrderedSourceOptions extends CallOptions {numerical_policy:'ordered_nonnegative_sum_v1'}
export interface OrderedSourceResult { rows:{id:string;bands:BulkBandResult[]}[];complete:boolean;numerical_policy:'ordered_nonnegative_sum_v1';metrics:Record<string,unknown>;provenance:Record<string,unknown> }
/** Exact IEEE metadata bits use 16 lowercase hex digits, never lossy JS integers. */
export interface ServingView {
  grid:{width:number;height:number;transform_f64_bits:string[];crs:string};
  raw_metadata:{bands:{scalar_type:string;nodata_f64_bits:string|null;scale_f64_bits:string;offset_f64_bits:string;unit:string|null;mask_flags:number;original_band_index:number;description:string}[];pixel_convention:string;source_band_count:number;source_overview?:number|null};
}
export interface ServingObjectAttestation {sha256:string;byte_length:number;selector_sha256:string;expected_view_sha256:string}
/** Provision only from a trusted complete typed-sample, mask and interpretation comparison. */
export interface ServingProfile {
  schema:'skarve_serving_profile_v1';profile_id:string;view_id:string;numerical_policy:'ordered_nonnegative_sum_v1';
  direct:{spec:SourceSpec;expected:ServingView};accelerated:{spec:SourceSpec;expected:ServingView};
  attestation:{kind:'owner_verified_full_view_v1';verifier:string;receipt_sha256:string;checks:('typed_sample_bits'|'mask_bytes'|'full_interpretation')[];samples_sha256:string;masks_sha256:string;interpretation_sha256:string;cells_per_band:number;direct:ServingObjectAttestation;accelerated:ServingObjectAttestation};
  accelerated_when:{enabled:boolean;access_classes:string[];bands:number[];polygons:[number,number];windows:[number,number];selected_cells:[number,number];envelope_width:[number,number];envelope_height:[number,number];envelope_cells:[number,number]};
}
export interface OrderedProfileOptions extends OrderedSourceOptions {view_id:string;access_class?:string}
export interface OrderedProfileResult extends OrderedSourceResult {routing:Record<string,unknown>}
export type Expression = {op:'band';band:number}|{op:'constant';value:number}|{op:'valid';input:Expression}|{op:'add'|'subtract'|'multiply'|'divide'|'normalized_difference'|'greater'|'greater_equal'|'less'|'and';left:Expression;right:Expression};
export interface BatchJob extends BackendSelection { zones:{id:string;version:string;geometry:Geometry}[];slices:{id:string;time?:string;variable?:string;source?:string;spec?:SourceSpec;bands?:number[];index?:string;expected_build_id?:string}[];crs:string;reproject?:boolean;options?:Omit<MeasureOptions,keyof BackendSelection|'signal'|'crs'|'strategy'>;expression?:Expression;mask?:Expression;schedule?:'feature'|'tile'|'mixed';geometry_layout?:'auto'|'compact'|'compact_shared'|'compact_rows'|'csr';tile_edge?:32|64|128|256|512;window_policy?:'fixed'|'source_layout';output_mode?:'full'|'numeric';budget?:{working_bytes?:number;geometry_bytes?:number;tile_bytes?:number;output_bytes?:number;max_windows?:number;decoded_bytes?:number;max_contributions?:number;workers?:1} }
export interface BatchRow {result_id:string;zone_id:string;zone_version:string;slice_id:string;time?:string|null;variable?:string|null;source_id?:string;grid_id?:string;mode?:string;bands:BandResult[];provenance?:BackendProvenance}
export interface BatchCheckpoint {version:1;fingerprint:string;next_row:number;pins:({source_id:string;grid_id:string;index_build_id:string|null}|null)[]}
export interface NativeNumericDescriptor {schema:'skarve_numeric_six_v1';mode:string;fingerprint:string;source_id:string;grid_id:string;slice_id:string;time:string|null;variable:string|null;statistics:Statistic[];bands:{band:number;unit:string|null}[]}
export interface ExactextractNumericDescriptor {schema:'skarve_exactextract_five_v1';statistics:Statistic[];provenance:BackendProvenance;slices:{slice_id:string;time:string|null;variable:string|null;source_id:string;grid_id:string;bands:number[]}[]}
export interface BatchPage {rows:BatchRow[];complete:boolean;checkpoint?:BatchCheckpoint|null;checkpoint_supported?:boolean;metrics:Record<string,unknown>;descriptor?:NativeNumericDescriptor|ExactextractNumericDescriptor;buffered_rows?:number;buffered_output_bytes?:number;provenance?:BackendProvenance}
export interface BatchOptions extends CallOptions {id?:string;maxRows?:number;checkpoint?:BatchCheckpoint;checkpointInterval?:number}
export type CleaveJob = BatchJob & {metrics?:Statistic[]};
export interface PrepareOptions extends CallOptions { backend?: 'row_blocks'|'hierarchy'|'cumulative_full'|'cumulative_blocked'; tile_edge?: number; columns?: number; bands?: number[] }
export interface JointPlannerOptions {mode?:'joint'|'greedy'|'fixed_request_first';model:{request_latency_ns:number;bandwidth_bytes_per_second:number};limits?:{max_states?:number;beam_width?:number;max_planner_bytes?:number;max_total_read_bytes?:number;max_requests?:number;max_range_transitions?:number};max_range_bytes?:number;max_summary_gap_bytes?:number;summary_reduction_ns?:number;raw_cell_reduction_ns?:number}
export interface FileMeasureOptions extends MeasureOptions { crs:string; path?:string; index?:string; raw_path?:string; expected_build_id?:string; read_memory_bytes?:number; summary_page_bytes?:0|4096|16384|65536; coalesce_raw?:boolean; forbidden_raw_tiles?:number[];joint_planner?:JointPlannerOptions }
export interface BandResult {
  fractional_sum?: number; covered_cell_equivalents?: number; selected_cell_equivalents?: number;
  missing_cell_equivalents?: number; outside_cell_equivalents?: number; intersecting_cell_count?: number; valid_cell_count?: number;
  coverage_weighted_mean?: number|null; min?: number|null; max?: number|null; status?: string; unit?: string|null;
  weighted_sum?: number; weight_sum?: number; weighted_mean?: number|null; histogram?: unknown;
  variance?:number|null;stddev?:number|null;weighted_variance?:number|null;weighted_stddev?:number|null;
  categories?:unknown;majority?:number|null;variety?:number;median?:number|null;weighted_median?:number|null;
  quantiles?:{probabilities:number[];values:(number|null)[]};weighted_quantiles?:{probabilities:number[];values:(number|null)[]};
  moment_diagnostics?:{rational_fallback?:boolean;weighted_rational_fallback?:boolean};
}
export interface MeasureResult { bands: BandResult[]; grid: Grid; source_id: string; mode: string; strategy?: string; timing_ms: Record<string,number>; plan?: unknown;provenance?:BackendProvenance; reprojected_from_crs?: string }
export class RasterEngineError extends Error { code: string }
export class RasterEngine {
  constructor(options?: { library?: string });
  readonly busy: boolean; readonly closed: boolean;
  readonly lastTiming: Record<string,unknown> | null;
  bulkReduce(windows:BulkWindow[],options?:BulkOptions):Promise<BulkResult>;
  request(request: Record<string,unknown>, options?: CallOptions): Promise<any>;
  open(id: string, rasterOrPath: Raster|string, options?: CallOptions): Promise<any>;
  compile(source: string, id: string, geometry: Geometry, crs: string, options?: CallOptions & { strategy?: 'direct'|'scanline'; debug_cells?: boolean; reproject?: boolean }): Promise<any>;
  measure(source: string, geometryOrPlan: Geometry|string, options?: MeasureOptions): Promise<MeasureResult>;
  prepare(source: string, options?: PrepareOptions): Promise<any>;
  prepareFile(path:string,index:string,options?:CallOptions & {tile_edge?:16|64|256;layout?:'band_major'|'cell_major'|'band_groups_4';summary_backend?:'flat'|'hierarchy'}):Promise<any>;
  measureFile(geometry:Geometry,options:FileMeasureOptions):Promise<MeasureResult>;
  registerFile(id: string, path: string, options?: CallOptions): Promise<any>;
  registerSource(id:string,spec:SourceSpec,options?:CallOptions):Promise<any>;
  sourceInfo(source:string,options?:CallOptions):Promise<any>;
  openSource(spec:SourceSpec|string,options?:CallOptions & {id?:string}):Promise<Source>;
  infuse(source:SourceSpec|string,options?:CallOptions & {id?:string}):Promise<Source>;
  infuseBuffer(descriptor:MemoryRasterDescriptor,options?:CallOptions & {id?:string}):Promise<Source>;
  compileSource(source:string,output:string,options?:CompileOptions):Promise<Record<string,unknown>>;
  exportHeader(source:string,options?:CallOptions & {maxBytes?:number;max_bytes?:number;includeDirectory?:boolean;include_directory?:boolean}):Promise<Buffer>;
  exportHeader(source:string,path:string|URL,options?:CallOptions & {maxBytes?:number;max_bytes?:number;includeDirectory?:boolean;include_directory?:boolean}):Promise<Record<string,unknown>>;
  verifySkv(source:SourceSpec|string,options?:CallOptions):Promise<Record<string,unknown>>;
  closeReader(source:string,options?:CallOptions):Promise<any>;
  measureSource(source:string,geometry:Geometry,options:MeasureOptions & {crs:string;index?:string;index_handle?:string;expected_build_id?:string;read_memory_bytes?:number;forbidden_raw_tiles?:number[];joint_planner?:JointPlannerOptions}):Promise<MeasureResult>;
  carvePartial(geometry:Geometry,options?:Omit<MeasureOptions,'backend'|'strategy'> & {source?:string;spec?:SourceSpec|string;metrics?:Statistic[];shard_window?:[number,number,number,number];dataset_id?:string}):Promise<Record<string,unknown>>;
  /** `complete` is false if part of the zone was not measured, and null if part of it lies outside all of the rasters. */
  mergePartials(partials:Record<string,unknown>[],options?:CallOptions):Promise<MeasureResult & {complete:boolean|null;shards_merged:number}>;
  cleaveColumns(job:CleaveJob,options?:CallOptions):Promise<CleaveColumnsResult>;
  inspectGeoParquet(location:string):Promise<Record<string,unknown>>;
  cleaveGeoParquet(job:Record<string,unknown>,options?:CallOptions):Promise<Record<string,unknown>>;
  queryGeoParquet(query:Record<string,unknown>,options?:CallOptions):Promise<Record<string,unknown>>;
  zonalStats(zones:ZonalZonesInput|ZonalPlan,raster:ZonalRasterInput,stats?:string|string[],options?:ZonalStatsOptions & {output:'columns'}):Promise<ZonalColumnsResult>;
  zonalStats(zones:ZonalZonesInput|ZonalPlan,raster:ZonalRasterInput,stats?:string|string[],options?:ZonalStatsOptions & {output:'geojson'}):Promise<ZonalFeatureCollection>;
  zonalStats(zones:ZonalZonesInput|ZonalPlan,raster:ZonalRasterInput,stats?:string|string[],options?:ZonalStatsOptions & {output?:'records'}):Promise<Record<string,unknown>[]>;
  zonalStats(zones:ZonalZonesInput|ZonalPlan,raster:ZonalRasterInput,stats?:string|string[],options?:ZonalStatsOptions):Promise<Record<string,unknown>[]|ZonalColumnsResult|ZonalFeatureCollection|string>;
  prepareZones(zones:ZonalZonesInput,raster:ZonalRasterInput,options?:Omit<PrepareZonesOptions,'library'>):Promise<ZonalPlan>;
  loadZonesPlan(path:string|URL,options?:CallOptions & {maxBytes?:number}):Promise<ZonalPlan>;
  readWindowSource(source:string,request:ReadWindowRequest,options?:{signal?:AbortSignal}):Promise<RawWindowResult>;
  sumSelectedSource(source:string,request:OrderedSourceRequest,options:OrderedSourceOptions):Promise<OrderedSourceResult>;
  sumSelected(profile:ServingProfile,request:OrderedSourceRequest,options:OrderedProfileOptions):Promise<OrderedProfileResult>;
  registerIndex(source:string,id:string,index:string,options?:CallOptions & {expected_build_id?:string;read_memory_bytes?:number}):Promise<any>;
  openIndex(source:string,index:string,options?:CallOptions & {id?:string;expected_build_id?:string;read_memory_bytes?:number}):Promise<Index>;
  indexInfo(id:string,options?:CallOptions):Promise<any>;
  closeIndex(id:string,options?:CallOptions):Promise<any>;
  measureSpherical(source:string,geometry:Geometry,options?:CallOptions & {index?:string;expected_build_id?:string;read_memory_bytes?:number}):Promise<any>;
  prepareSource(source:string,index:string,options?:CallOptions & {tile_edge?:16|64|256;layout?:'band_major'|'cell_major'|'band_groups_4';summary_backend?:'flat'|'hierarchy';boundary_source?:'original'|'normalized'}):Promise<any>;
  batchPages(job:BatchJob,options?:BatchOptions):AsyncGenerator<BatchPage>;
  cleave(job:CleaveJob,options?:BatchOptions):AsyncGenerator<BatchPage>;
  batch(job:BatchJob,options?:BatchOptions):AsyncGenerator<BatchRow>;
  configureFileCache(bytes: number, options?: CallOptions): Promise<any>;
  measureRegisteredFile(source: string, geometry: Geometry, options: Omit<MeasureOptions,'strategy'> & {crs:string}): Promise<MeasureResult>;
  clearFileCache(options?: CallOptions): Promise<any>;
  closeFile(source: string, options?: CallOptions): Promise<any>;
  closeSource(source: string, options?: CallOptions): Promise<any>;
  stats(options?: CallOptions): Promise<any>;
  cancel(): void;
  close(): Promise<void>;
}

export class Source {
  readonly id:string; readonly metadata:any; readonly closed:boolean;
  inspect(options?:CallOptions):Promise<any>;
  /** Observational counters only; no source-identity claim or network I/O. */
  metrics(options?:CallOptions):Promise<any>;
  /** Renew original per-query traffic limits; cumulative counters and failure invalidation remain. */
  beginQuery(options?:CallOptions):Promise<any>;
  withVerifiedQuery<T>(action:(source:Source)=>Promise<T>, options?:CallOptions & {renewBudget?:boolean}):Promise<T>;
  measure(geometry:Geometry,options:MeasureOptions & {crs:string;index?:string;expected_build_id?:string;read_memory_bytes?:number}):Promise<MeasureResult>;
  readWindow(request:ReadWindowRequest,options?:{signal?:AbortSignal}):Promise<RawWindowResult>;
  sumSelected(request:OrderedSourceRequest,options:OrderedSourceOptions):Promise<OrderedSourceResult>;
  zonalStats(zones:ZonalZonesInput|ZonalPlan,stats?:string|string[],options?:ZonalStatsOptions & {output:'columns'}):Promise<ZonalColumnsResult>;
  zonalStats(zones:ZonalZonesInput|ZonalPlan,stats?:string|string[],options?:ZonalStatsOptions & {output:'geojson'}):Promise<ZonalFeatureCollection>;
  zonalStats(zones:ZonalZonesInput|ZonalPlan,stats?:string|string[],options?:ZonalStatsOptions & {output?:'records'}):Promise<Record<string,unknown>[]>;
  zonalStats(zones:ZonalZonesInput|ZonalPlan,stats?:string|string[],options?:ZonalStatsOptions):Promise<Record<string,unknown>[]|ZonalColumnsResult|ZonalFeatureCollection|string>;
  carve(options:CarveOptions & {index?:string;index_handle?:string;expected_build_id?:string;read_memory_bytes?:number}):Promise<MeasureResult>;
  carvePartial(options:CarvePartialOptions):Promise<Record<string,unknown>>;
  openIndex(index:string,options?:CallOptions & {id?:string;expected_build_id?:string;read_memory_bytes?:number}):Promise<Index>;
  prepare(index:string,options?:CallOptions & {tile_edge?:16|64|256;layout?:'band_major'|'cell_major'|'band_groups_4';summary_backend?:'flat'|'hierarchy';boundary_source?:'original'|'normalized'}):Promise<any>;
  ward(index:string,options?:CallOptions & {tile_edge?:16|64|256;layout?:'band_major'|'cell_major'|'band_groups_4';summary_backend?:'flat'|'hierarchy';boundary_source?:'original'|'normalized'}):Promise<any>;
  compile(output:string,options?:CompileOptions):Promise<Record<string,unknown>>;
  exportHeader(options?:CallOptions & {maxBytes?:number;max_bytes?:number;includeDirectory?:boolean;include_directory?:boolean}):Promise<Buffer>;
  exportHeader(path:string|URL,options?:CallOptions & {maxBytes?:number;max_bytes?:number;includeDirectory?:boolean;include_directory?:boolean}):Promise<Record<string,unknown>>;
  close():Promise<void>;
}
export function zonalStats(zones:ZonalZonesInput|ZonalPlan,raster:ZonalRasterInput,stats?:string|string[],options?:ZonalStatsCallOptions & {output:'columns'}):Promise<ZonalColumnsResult>;
export function zonalStats(zones:ZonalZonesInput|ZonalPlan,raster:ZonalRasterInput,stats?:string|string[],options?:ZonalStatsCallOptions & {output:'geojson'}):Promise<ZonalFeatureCollection>;
export function zonalStats(zones:ZonalZonesInput|ZonalPlan,raster:ZonalRasterInput,stats?:string|string[],options?:ZonalStatsCallOptions & {output?:'records'}):Promise<Record<string,unknown>[]>;
export function zonalStats(zones:ZonalZonesInput|ZonalPlan,raster:ZonalRasterInput,stats?:string|string[],options?:ZonalStatsCallOptions):Promise<Record<string,unknown>[]|ZonalColumnsResult|ZonalFeatureCollection|string>;
export interface PrepareZonesOptions extends CallOptions {
  crs?: string;
  rasterCrs?: string;
  reproject?: boolean;
  invalid?: 'error'|'null'|'repair';
  include?: string|string[]|boolean;
  layer?: string;
  tileSize?: [number,number];
  threads?: number;
  maxBytes?: number;
  library?: string;
}
export class ZonalPlan {
  readonly id: string;
  readonly info: Record<string,unknown>;
  readonly grid: Record<string,unknown>;
  readonly tileSize: [number,number];
  readonly retainedBytes: number;
  readonly buildMs: number;
  readonly rows: number;
  readonly touching: number;
  readonly includedColumns: string[];
  readonly closed: boolean;
  zonalStats(raster:ZonalRasterInput,stats?:string|string[],options?:Omit<ZonalStatsOptions,'crs'|'reproject'|'invalid'|'include'|'layer'> & {output:'columns'}):Promise<ZonalColumnsResult>;
  zonalStats(raster:ZonalRasterInput,stats?:string|string[],options?:Omit<ZonalStatsOptions,'crs'|'reproject'|'invalid'|'include'|'layer'> & {output?:'records'}):Promise<Record<string,unknown>[]>;
  zonalStats(raster:ZonalRasterInput,stats?:string|string[],options?:Omit<ZonalStatsOptions,'crs'|'reproject'|'invalid'|'include'|'layer'>):Promise<Record<string,unknown>[]|ZonalColumnsResult|string>;
  save(path:string|URL,options?:CallOptions):Promise<{bytes:number;blake3:string;write_ms:number}>;
  close():Promise<void>;
}
export function prepareZones(zones:ZonalZonesInput,raster:ZonalRasterInput,options?:PrepareZonesOptions):Promise<ZonalPlan>;
export function loadZonesPlan(path:string|URL,options?:CallOptions & {maxBytes?:number;library?:string}):Promise<ZonalPlan>;
/** Files that lie side by side, as one raster. Where several have a pixel, the first counts in which it is not missing. */
export function mosaic(files:string|URL|Iterable<string|URL>,options?:Omit<SourceSpec,'location'|'locations'>):SourceSpec;
export { RasterEngine as Skarve, RasterEngine as Engine, RasterEngineError as SkarveError };
export default RasterEngine;

export class Index {
  readonly id:string; readonly source:string; readonly metadata:any; readonly closed:boolean;
  inspect(options?:CallOptions):Promise<any>;
  measure(geometry:Geometry,options:MeasureOptions & {crs:string}):Promise<MeasureResult>;
  close():Promise<void>;
}

/** Original samples; independent mask bytes; no normalization or resampling. */
export type RawScalarValues = Uint8Array | Int8Array | Uint16Array | Int16Array | Uint32Array | Int32Array | Float32Array | Float64Array;
export interface ReadWindowRequest {
  window: [number,number,number,number];
  /** Distinct bands in output order. Up to rawMetadata.maxWindowBands when
   * advertised (64); older runtimes are limited to maxReadBands. Native groups
   * share one verification boundary and the existing output/working caps. */
  bands: number[];
  maxBytes?: number;
  workingBytes?: number;
}
export interface RawWindowResult {
  abiVersion: 1;
  width: number; height: number; byteLength: number;
  bands: Array<{ sourceBand:number; scalarType:string; values:RawScalarValues; mask:Uint8Array;
    byteOffset:number; byteLength:number; maskOffset:number; maskLength:number;
    metadata:{ nodataBits:string|null; scaleBits:string; offsetBits:string; maskFlags:number; originalBandIndex:number; description:string; unit:string|null } }>;
  grid: Record<string,unknown>;
  /** Native raw groups executed sequentially; present on grouped-window runtimes. */
  rawReadGroups?: number;
  identity: unknown; diagnostics: unknown; readMetrics: unknown;
  reservedBytes: { output:number; reader:number; control:number; working:number; retainedSource:number };
}
