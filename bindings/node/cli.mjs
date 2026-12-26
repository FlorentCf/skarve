#!/usr/bin/env node
// The command `skarve`. The library does all of its work.
import { nativeApi, resolveLibrary } from './library.mjs';

const args = process.argv.slice(2);
try {
  const { lib } = nativeApi(resolveLibrary());
  process.exitCode = lib.func('int re_main(size_t count, const char **arguments)')(args.length, args);
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
