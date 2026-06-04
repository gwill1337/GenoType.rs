# GenoType.rs

## About
I created this project as a digital metaphor for biological DNA and tree seeds.

The main goal was to write functional, double-mode graphics software in Rust and then compress the codebase as tightly as possible while maintaining structure and logic. The application was successfully refactored **from 256 lines of code down to just 74 lines** (including comments).

All explanations, architectural concepts, and optimization techniques are detailed below.

## Features
`GenoType.rs` operates in two distinct procedural generation modes:
* **Seed Mode:** Grows a procedural tree using fractal mathematics.
* **DNA Mode:** Renders an animated, spinning 3D-like DNA double helix..

### How to run:
1. **To run Seed Mode:** Simply compile and execute the binary as usual (`cargo run --release`).
2. **To run DNA Mode:** Rename the compiled executable file to include `"dna"` in its name (e.g., `dna.exe`) and launch it.

## Code architecture and review:
If we treat the architecture of `GenoType.rs` as a biological organism, its source code follows this genetic structure:   
```
Core Genome/   
├── Organells/Crates/Imports/    
├── Codons/Constants/   
├── Phenotype/State/   
├── StructuralGenes/Implements/   
└── HoxGenes/Main function/
```   


### Optimization & Compression Techniques
Here are the three primary methods used to mutate and compress the codebase:

#### 1. Struct Fields Packing & Minification:
Condensing spatial layout and grouping struct fields onto a single line to reduce vertical boilerplate:  
   
**Before**
```rust
struct FractallApp {
    window: Option<Rc<Window>>,
    context: Option<Context<Rc<Window>>>,
    surface: Option<Surface<Rc<Window>, Rc<Window>>>,
    start_time: Instant,
    is_dna: bool,
    zoom: f32,
    modifiers: ModifiersState,
}
```

**After**
```rust
struct FractallApp {w: Option<Rc<Window>>, c: Option<Context<Rc<Window>>>, s: Option<Surface<Rc<Window>, Rc<Window>>>, st: Instant, dna: bool, z: f32, md: ModifiersState}
```

#### 2. Vectorization & Inline Destructuring
Replacing redundant intermediate variables with immediate values and utilizing Rust's tuple destructuring for math transformations:

**Before**
```rust
    let y = start_y - (i as f32 * 4.5); 
    let angle = (i as f32 * 0.15) + (time * 2.0); 
    let radius = 50.0; 
    
    let x1 = cx + angle.sin() * radius;
    let x2 = cx - angle.sin() * radius;

    let z_depth = angle.cos();
    let alpha = ((z_depth + 1.2) / 2.2 * 255.0) as u8;
```
**After**
```rust
    let (x1, x2, alpha) = (cx + a.sin() * 50.0, cx - a.sin() * 50.0, ((a.cos() + 1.2) / 2.2 * 255.0) as u8);
```


#### 3. Replacing Iterators with Functional Closures
Converting heavy imperative `for` loops into functional stream adapters using `from_be_bytes` for ultra-fast, single-line ARGB pixel conversion:

**Before**
```rust
    for (buf_pixel, skia_pixel) in buffer.iter_mut().zip(pixmap.pixels()) {
    let a = skia_pixel.alpha() as u32;
    let r = skia_pixel.red() as u32;
    let g = skia_pixel.green() as u32;
    let b = skia_pixel.blue() as u32;
    *buf_pixel = (a << 24) | (r << 16) | (g << 8) | b;
}
```
**After**
```rust
    buf.iter_mut().zip(pim.pixels()).for_each(|(b, p)| *b = u32::from_be_bytes([p.alpha(), p.red(), p.green(), p.blue()]));
```


## Variables:
almost all variables can be found in the [legacy]() version of the GenoType.rs:


 * W = Width
 * H = Height
 * w = window
 * c = context
 * s = surface
 * st = start_time
 * dna = dna(bool)
 * md = modifiers
 * buf = buffer
 * pim = pixmap
 * t = time
 * can = canvas
 * pos = position
 * a = angle
 * l = lenght
 * d = depth
 * tf = transform
 * cl = current_length
 * stp = step
 * grs = growth_speed
 * prog = progress
 * pb = pathbuilder
 * pnt = paint
 * stroke = stroke
 * spr = spread = 0.45
 * cx = center_x
 * sy = start_y
 * rad = radius
 * zd = z_depth
 * r = rect
 * ev = event


