# Synthetic image fixture

`synthetic.png` is a 512 x 384 checkerboard of two colours with 32-pixel tiles.  
It holds no document, identity, photograph or personal data.  
Its PNG `Comment` field holds `synthetic-test-metadata`, to check that marking removes metadata.

The command line, C library, WebAssembly, browser and native application tests share it.  
It was written by an established encoder, not by a PNG or CRC implementation of the project.  
Rust unit tests also build their own images with the `image` crate.

SHA-256: `f97bc503ec676a1b3b5789c600f8d3c140f356af7ad69739e1a19d6f3468bda1`

The same picture can be written again with the `png` crate:

```sh
cargo xtask fixture --output target/synthetic.png
```

The compressed bytes of a new file differ, so the SHA-256 identifies the committed file only.  
The contract of the tests is the pixel pattern and the removal of the metadata.
