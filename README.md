# fs-object-raster

The raw picture value: width, height, a pixel format from a closed set (`rgb8`, `rgba8`) and the pixel bytes, top row first. The checked constructor `Raster::new` is the only way to make one: sizes above zero and under a compiled ceiling, bytes exactly width x height x channels. Shared by the picture format packages (`fs-format-png`, later JPEG XL), so none depends on the other.

Not here: a codec, a file format, a text form (picture bytes are no text, so there is no object kind), colour management.

AI participation: written with Claude Sonnet 5.5.
