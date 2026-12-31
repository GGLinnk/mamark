# Visible preview

## Interactive preview of the native application

The application prepares an image when the source, font or preview size changes.  
It decodes it once, applies its orientation, flattens transparency and keeps a reduced copy.

Later requests carry a session identifier and the visible settings, neither image nor font.  
The cache keeps one background and one glyph mask, without key, file or history.

The source dimensions still set placement, spacing, font size and composition.  
The result approximates the export: it is not a pixel-exact reduction of it.  
The export renders at source resolution with the same renderer.

`PreparedPreview` of the Rust crate takes a longest edge within `ResourceLimits::max_session_edge`.  
Changing that size prepares a new session.

The application releases a session when another replaces it, or when marking is left.  
A late release closes its own session only.

## Exact preview

`preview_png` renders at full resolution, then reduces to `max_edge` when the image is larger.  
Without reduction, its pixels equal those of a visible-only export with the same settings.

The command line, the C library, the WebAssembly package and the browser worker use it.  
The browser worker decodes the image on each request.

## Rendering

Glyphs are rasterised by `ab_glyph` or `font8x8`, and images are read, resized and written by `image`.  
The renderer clips each scanline to the rotated strip of text before sampling and blending.  
The interactive preview uses fast lossless PNG compression.

## Scheduling

Pending edits are merged, and one render runs at a time with a short interval.  
An intermediate frame of the same document can appear while newer settings wait.  
The progress indicator stays until the latest settings are rendered.

Changing the document, font or mode discards older results.  
An export waits for the running preview.

## Limits

Preview settings hold neither secret nor invisible mark, and unknown JSON fields are refused.  
Preparing a very large image is costly, and its memory peak is not bounded by the retained copy.  
The preview does not show that an invisible mark is embedded.

## Measuring

```sh
cargo bench --locked -p mamark-core --bench preview_latency
```

The benchmark measures a full render, a preparation and a warm render of a synthetic 12-megapixel image.  
It says nothing about IPC or a phone.  
The Android acceptance script records the delay from input to decoded image on its own fixture.
