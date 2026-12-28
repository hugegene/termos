# Finding: which programs can draw an SVG file for the finder's preview (2026-12-28)

**Used by:** [plan: SVG files preview as pictures](../plans/2026-12-28-svg-preview.md)

## Question

The finder shows an `.svg` file as its XML text. To show the picture instead, something has to draw it. The plan's
choice of what draws it depends on these facts:

1. Which programs on a machine like the dev box can draw an SVG, and do they draw it correctly?
2. How do we ask each for a picture that fits a 1600-pixel box (`Limits::max_image_side`) and keeps the SVG's
   shape?
3. How fast is each?
4. What comes back where the SVG is transparent, since the finder's pictures have no transparency?
5. What does each say about a broken file, and how can we tell "this ffmpeg can't draw SVG" from "this file is
   broken"?
6. If we linked a Rust crate instead, which one, and what are its licence and dependencies?

## Method

Dev machine: 12th Gen Intel Core i7-12650H (16 CPUs), Ubuntu 24.04.5 LTS, Linux 6.8.0-155.

- **ffmpeg** 6.1.1-3ubuntu5 (installed; built with `--enable-librsvg`).
- **ImageMagick** 6.9.12-98 (`convert`, installed; `rsvg-convert` is the program it hands SVG to, and that isn't
  installed, so it uses its own SVG code).
- **rsvg-convert** 2.58.0 is **not installed**. The package `librsvg2-bin` was downloaded and unpacked in a
  scratch folder, without installing it, and run from there (its library, `librsvg2-2` 2.58.0, is installed):

  ```sh
  apt-get download librsvg2-bin            # librsvg2-bin_2.58.0+dfsg-1ubuntu0.1_amd64.deb, 2.3 MB
  dpkg -x librsvg2-bin_*.deb rsvg          # rsvg/usr/bin/rsvg-convert
  R=rsvg/usr/bin/rsvg-convert
  ```

**The files:** `site/logo.svg` (974 bytes: a `viewBox` of 64×64, no `width` or `height`, a clip path, strokes), and
these, each one line unless noted:

| name | what it is |
|---|---|
| `wide.svg` | `viewBox="0 0 200 100"`, no `width` or `height` |
| `sized.svg` | `width="200" height="100"`, no `viewBox` |
| `tall.svg` | an XML declaration, a DOCTYPE and a comment, then `width="100px" height="300px" viewBox="0 0 10 30"` |
| `units.svg` | `width="10cm" height="5cm" viewBox="0 0 200 100"` |
| `nosize.svg` | no `width`, `height` or `viewBox`; one rectangle 200×50 at (10, 10) |
| `percent.svg` | `width="100%" height="100%" viewBox="0 0 300 100"` |
| `alpha.svg` | `viewBox="0 0 100 100"`; left half red at 50% opacity, top right quarter black, the rest empty |
| `text.svg` | `viewBox="0 0 300 80"` with a `<text>` |
| `broken.svg` | cut off in the middle of a tag |
| `empty.svg` | 0 bytes |
| `words.svg` | `just some words` |

**The commands:**

```sh
SVG=site/logo.svg
# 1 and 3: draw the logo (three runs each, /usr/bin/time -f %e)
ffmpeg -v error -nostdin -i $SVG -frames:v 1 -f image2pipe -c:v ppm - > ff-default.ppm
ffmpeg -v error -nostdin -width 1600 -height 1600 -keep_ar 1 -i $SVG -frames:v 1 -f image2pipe -c:v ppm - > ff.ppm
convert -density 600 $SVG conv-d600.png
$R -a -w 1600 -h 1600 -b white -f png $SVG > rc-1600.png
# 2: sizes, for each sample file
$R -a -w 1600 -h 1600 -b white $f.svg | file -          # asked to fit a 1600 box
$R $f.svg | file -                                      # its own size
ffprobe -v error -show_entries stream=width,height -of csv=p=0 $f.svg
ffmpeg -v error -nostdin -c:v librsvg -width 1600 -height 1600 -i $f.svg -frames:v 1 -f image2pipe -c:v ppm - | head -c 20
# 4: transparency. ffmpeg as raw RGBA and as PPM; rsvg-convert with and without -b white
ffmpeg -v error -nostdin -c:v librsvg -width 100 -height 100 -keep_ar 0 -i alpha.svg -frames:v 1 -f rawvideo -pix_fmt rgba - > alpha-ff.rgba
ffmpeg -v error -nostdin -c:v librsvg -width 100 -height 100 -keep_ar 0 -i alpha.svg -frames:v 1 -f image2pipe -c:v pam - | head -c 80
$R -w 100 -h 100 alpha.svg > alpha-rc.png;  $R -w 100 -h 100 -b white alpha.svg > alpha-rc-white.png
# 5: broken files, and a decoder that doesn't exist
$R -a -w 1600 -h 1600 broken.svg
ffmpeg -v error -nostdin -c:v librsvg -width 1600 -height 1600 -i broken.svg -frames:v 1 -f image2pipe -c:v ppm -
ffmpeg -v error -nostdin -c:v nosuchdecoder -i wide.svg -frames:v 1 -f image2pipe -c:v ppm -
# 3: the six largest .svg files over 150 KB under /usr/share and the home folder, timed with date +%s%N
# 6: crates.io, as in the dependency-licences finding
GET https://crates.io/api/v1/crates/<name>   and   /<name>/<version>/dependencies   (generic User-Agent)
```

The pictures were looked at, and single pixels read with a few lines of Python.

## Results

### 1. Who draws the logo correctly

| program | result |
|---|---|
| ffmpeg (librsvg) | **correct**: the purple tile with round corners, the prompt, the cursor, the waves |
| rsvg-convert | **correct**, the same drawing |
| ImageMagick `convert` (its own SVG code) | **wrong**: a white round-cornered shape covers the tile; only the yellow cursor and the corners show |

`ffmpeg -decoders` lists `librsvg  Librsvg rasterizer (codec svg)`; `convert -list format` lists
`MSVG  ImageMagick's own SVG internal renderer` and the delegate `svg => "rsvg-convert' -o '%o' '%i"`.

### 2. Sizes

| file | rsvg-convert, own size | rsvg-convert `-a -w 1600 -h 1600` | ffprobe | ffmpeg `-width 1600 -height 1600` |
|---|---|---|---|---|
| `logo.svg` | 64 × 64 | 1600 × 1600 | 100,100 | 1600 1600 |
| `wide.svg` | 200 × 100 | 1600 × 800 | 100,100 | 1600 1600 |
| `sized.svg` | 200 × 100 | 1600 × 800 | 200,100 | 1600 800 |
| `tall.svg` | 100 × 300 | 534 × 1600 | 100,300 | 1600 4800 |
| `units.svg` | 378 × 189 | 1600 × 800 | 354,177 | 1600 800 |
| `nosize.svg` | 200 × 50 | 1600 × 400 | 100,100 | 1600 1600 |
| `percent.svg` | 300 × 100 | 1600 × 534 | 100,100 | 1600 1600 |
| `alpha.svg` | 100 × 100 | 1600 × 1600 | 100,100 | 1600 1600 |
| `text.svg` | 300 × 80 | 1600 × 427 | 100,100 | 1600 1600 |

Other ffmpeg runs on the logo: no size options gave `100 100`; `-width 1600 -keep_ar 1` gave `1600 100`;
`-width 800 -height 400 -keep_ar 1` gave `800 400`.

ffmpeg's options, from `ffmpeg -h decoder=librsvg`:

```
-width   <int>      Width to render to (0 for default)
-height  <int>      Height to render to (0 for default)
-keep_ar <boolean>  Keep aspect ratio with custom width/height (default true)
```

### 3. Speed

The logo, three runs each: ffmpeg 0.03 s, 0.03 s, 0.03 s (at its default size and at 1600 × 1600);
rsvg-convert at 1600 × 1600, 0.05 s, 0.05 s, 0.05 s; `convert` 0.01 s (the wrong picture).

The six largest `.svg` files found, each drawn to fit 1600 pixels, one run:

| file | bytes | rsvg-convert | ffmpeg |
|---|---|---|---|
| `01_annotated.svg` | 3,564,714 | 306 ms | 307 ms |
| `civitai.svg` | 1,550,416 | 331 ms | 529 ms |
| `markers.svg` | 893,088 | 28 ms, no picture | 64 ms |
| `requests-logo.svg` | 883,794 | 444 ms | 739 ms |
| `markers.svg` (another) | 638,969 | 47 ms, no picture | 87 ms |
| `extensions.svg` | 432,989 | 282 ms | 572 ms |

For both `markers.svg` files, which hold only `<defs>` and no size, rsvg-convert wrote
`The SVG /home/…/markers.svg has no dimensions` and no picture.

### 4. Transparency

`alpha.svg` at 100 × 100; pixels are (red, green, blue[, alpha]):

| | half-red, at (25, 50) | black, at (75, 25) | empty, at (75, 75) |
|---|---|---|---|
| ffmpeg, raw RGBA | (128, 0, 0, 128) | (0, 0, 0, 255) | (0, 0, 0, 0) |
| ffmpeg, PPM | (128, 0, 0) | (0, 0, 0) | (0, 0, 0) |
| rsvg-convert, PNG | (255, 0, 0, 128) | (0, 0, 0, 255) | (0, 0, 0, 0) |
| rsvg-convert `-b white`, PNG | (255, 127, 127) | (0, 0, 0) | (255, 255, 255) |

ffmpeg's PAM output starts `WIDTH 100`, `HEIGHT 100`, `DEPTH 4`, `MAXVAL 255`, `TUPLTYPE RGB_ALPHA`. The logo as
PPM from ffmpeg has black corners.

### 5. Broken files

```
$ rsvg-convert -a -w 1600 -h 1600 broken.svg                                    (exit 1)
Error reading SVG broken.svg: XML parse error: Error domain 1 code 77 on line 1 column 83 of data: Premature end of data in tag svg line 1
$ rsvg-convert … empty.svg                                                      (exit 1)
Error reading SVG empty.svg: XML parse error: Input file is too short
$ rsvg-convert … words.svg                                                      (exit 1)
Error reading SVG words.svg: XML parse error: Error domain 1 code 4 on line 1 column 1 of data: Start tag expected, '<' not found

$ ffmpeg … -c:v librsvg … -i broken.svg …                                       (exit 69)
[librsvg @ 0x637f1adb7fc0] Error parsing svg: XML parse error: Error domain 1 code 77 on line 1 column 83 of data: Premature end of data in tag svg line 1
$ ffmpeg … -i empty.svg …                                                       (exit 183)
[in#0 @ 0x55ea30038e00] Error opening input: Invalid data found when processing input
$ ffmpeg … -c:v nosuchdecoder -i wide.svg …
Unknown decoder 'nosuchdecoder'
Error opening input file wide.svg.
Error opening input files: Decoder not found
```

### 6. The crate that could draw SVG inside `tos`

crates.io, 2026-12-28:

| crate | version | licence | last updated | downloads (90 d) |
|---|---|---|---|---|
| resvg | 0.51.0 | Apache-2.0 OR MIT | 2026-12-07 | 29,929,002 |
| usvg | 0.51.0 | Apache-2.0 OR MIT | 2026-12-07 | 31,191,220 |
| tiny-skia | 0.12.0 | BSD-3-Clause | 2026-02-02 | 51,913,217 |
| fontdb | 0.24.0 | MIT | 2026-07-29 | 29,830,218 |

- resvg's dependencies: `filtra`, `log`, `pico-args`, `rgb`, `svgtypes`, `tiny-skia`, `usvg`; optional `gif`,
  `image-webp`, `zune-jpeg`.
- usvg's: `data-url`, `filtra_types`, `imagesize`, `kurbo`, `log`, `pico-args`, `roxmltree`, `simplecss`,
  `siphasher`, `strict-num`, `svgtypes`, `tiny-skia-path`; optional `base64`, `flate2`, `fontdb`, `harfrust`,
  `skrifa`, `unicode-bidi`, `unicode-script`, `unicode-vo`, `xmlwriter`.
- None of resvg, usvg, tiny-skia or fontdb is in `~/.cargo/registry`, so nothing here could be built with them
  without `cargo fetch`.

## Conclusions

- **Two programs draw SVG correctly here, and both use librsvg:** `rsvg-convert` and an ffmpeg built with
  librsvg. ImageMagick's own SVG code draws the logo wrong, so it isn't one to use.
- **This machine has ffmpeg with librsvg and not `rsvg-convert`.** A preview that can use either works here
  with nothing installed.
- **`rsvg-convert -a -w N -h N -b white` does the whole job in one run:** the picture fits the box, keeps its
  shape whatever the file says about its size (a `viewBox` only, units, percentages, nothing at all), and is on
  white.
- **ffmpeg needs to be told the shape.** It knows a file's shape only when the file has a `width` and a
  `height`. For a file with only a `viewBox`, such as the logo, it draws into whatever box it is given (a square
  for a wide picture, with empty bands), and `ffprobe` reports 100 × 100. Given only a width, it can also return
  a picture three times the box (`tall.svg`: 1600 × 4800). So for ffmpeg the SVG's `width`, `height` and
  `viewBox` have to be read from the file first, and both sizes passed, with `-keep_ar 0`.
- **Speed is no concern:** 30–50 ms for the logo, and 0.3–0.75 s for files of 0.4–3.6 MB. rsvg-convert was as
  fast as ffmpeg or faster on every large file.
- **Transparent parts need a background.** As PPM, ffmpeg's are black. Its RGBA pixels are multiplied by their
  alpha already (half-opaque red is (128, 0, 0, 128)), so on white each channel is `colour + (255 − alpha)`:
  (255, 127, 127), the pixel `rsvg-convert -b white` gives.
- **Telling a missing decoder from a broken file:** naming the decoder (`-c:v librsvg`) makes an ffmpeg without
  it say `Unknown decoder 'librsvg'`, which no broken file produces. That was checked with a made-up decoder
  name, because no ffmpeg without librsvg was at hand.
- **Messages:** rsvg-convert's name the file's path, and ffmpeg's start with `[librsvg @ 0x…]`; both are worth
  trimming before they are shown.
- **A crate is possible but couldn't be tried.** resvg is permissively licensed and widely used. Its size in
  the binary, its speed and whether its whole tree passes `cargo deny` are **unknown**: it isn't in the local
  registry.
- **Not measured:** macOS. Whether Homebrew's ffmpeg has librsvg is unknown; `brew install librsvg` is where
  `rsvg-convert` comes from there. Versions of librsvg before 2.52, whose `rsvg-convert` is a different program
  with the same options, weren't run either.
