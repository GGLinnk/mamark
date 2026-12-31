# mamark-core

Pure Rust image watermarking without filesystem, network or interface dependencies.

```rust,no_run
use mamark_core::{InvisibleMark, Label, MarkOptions, SecretKey, verify_image, watermark_png};

let label = Label::new("COPY FOR RECIPIENT / PURPOSE")?;
let key = SecretKey::new("supply-a-cryptographically-random-secret")?;
let options = MarkOptions {
    label: label.clone(),
    invisible_mark: InvisibleMark::Keyed(key.clone()),
    ..Default::default()
};
let source = std::fs::read("source.png")?;
let output = watermark_png(&source, &options, None)?;
assert!(verify_image(&output, &label, &key)?.detected);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Input is PNG, JPEG or WebP.  
The output is an opaque PNG without the original metadata, with the EXIF orientation applied.  
Decoding is bounded in size, pixels and memory, as `ResourceLimits` sets.

The invisible mark is a keyed statistical marker, never a proof of authenticity or integrity.  
`SECURITY.md` of the repository states what the marks do and do not guarantee.
