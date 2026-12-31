# Watermark

## Visible mark

The application composes free text, or a recipient message: recipient, purpose, holder, validity dates and reference.  
Dates are checked against the calendar and each other.  
A validity is a statement on the copy: nothing disables or deletes the file.

The application varies angle, place, size, colour, opacity and wave from a random seed.  
Varying the weight and the slant of characters is an option, off by default.

Preview and export use the same seed.  
The crate, the C library and the WebAssembly package take the same settings, and the command line draws the uniform layout.

## Invisible mark

The v1 mark is a keyed 128-bit tag spread over the image.  
It does not carry the message: verifying needs the exact message and key.  
Images marked with v1 stay readable by later versions.

Its resistance to resizing, rotation, recompression, erasure and cropping has not been measured.  
The variation of the visible mark has not been shown to defeat automated removal or repainting.

## Planned

- A versioned format that carries the whole message and is read without knowing it.
- Published tests of that format against transformations, with their failures.
- Variation across several fonts.
