# GameBoy Screen Rendering Guide for Web Application

This document outlines how to implement screen rendering for the MacBoy GameBoy emulator in a web application using WebAssembly and HTML5 Canvas.

## GameBoy Display Specifications

### Hardware Specifications
- **Resolution**: 160×144 pixels
- **Colors**: 4 shades of gray (monochrome)
- **Refresh Rate**: ~59.7 Hz
- **Pixel Aspect Ratio**: 1:1 (square pixels)
- **Color Palette**: 
  - Color 0: White (#FFFFFF)
  - Color 1: Light Gray (#AAAAAA) 
  - Color 2: Dark Gray (#555555)
  - Color 3: Black (#000000)

### Display Layers
1. **Background Layer**: 256×256 pixel tilemap, 160×144 viewport
2. **Window Layer**: Overlaid on background, can be positioned
3. **Sprite Layer**: Up to 40 sprites, 8×8 or 8×16 pixels each
4. **Priority System**: Sprites can appear behind or in front of background

## Current GPU Implementation Analysis

### VRAM Structure (from `gpu.rs`)
```rust
pub struct VRAM {
    memory: Box<[u8; 0x2000]>,  // 8KB video memory
    oam: Box<[u8; 0xA0]>,       // Object Attribute Memory (sprites)
    lcdc: LCDC,                 // LCD Control register
    ticks: u64,                 // Timing counter
}
```

### LCDC Register (LCD Control)
```rust
pub struct LCDC {
    lcd_enabled: bool,            // bit 7 - Master LCD enable
    window_tile_map_select: bool, // bit 6 - Window tilemap area
    window_display_toggle: bool,  // bit 5 - Window enable
    bg_window_tile_select: bool,  // bit 4 - BG/Window tile data area
    bg_tile_map_select: bool,     // bit 3 - BG tilemap area  
    sprite_size: bool,            // bit 2 - Sprite size (8×8 or 8×16)
    sprite_display: bool,         // bit 1 - Sprite enable
    bg_display: bool,             // bit 0 - BG/Window enable
}
```

## Implementation Strategy

### Phase 1: Basic WebAssembly Interface

#### 1.1 Add Screen Buffer to VRAM
```rust
// Add to gpu.rs
impl VRAM {
    // Add screen buffer for rendered pixels
    screen_buffer: Box<[u8; 160 * 144 * 4]>, // RGBA format
    
    pub fn get_screen_buffer(&self) -> *const u8 {
        self.screen_buffer.as_ptr()
    }
    
    pub fn render_frame(&mut self) {
        // Main rendering function - converts GameBoy graphics to RGBA
        self.render_background();
        self.render_window();  
        self.render_sprites();
    }
}
```

#### 1.2 WebAssembly Bindings
```rust
// Add to debug_api.rs or new rendering module
#[wasm_bindgen]
impl GameBoyDebugger {
    #[wasm_bindgen]
    pub fn get_screen_buffer_ptr(&self) -> *const u8 {
        self.cpu.mmu.gpu.get_screen_buffer()
    }
    
    #[wasm_bindgen]
    pub fn render_frame(&mut self) {
        self.cpu.mmu.gpu.render_frame();
    }
    
    #[wasm_bindgen]
    pub fn get_screen_width(&self) -> u32 { 160 }
    
    #[wasm_bindgen]  
    pub fn get_screen_height(&self) -> u32 { 144 }
}
```

### Phase 2: JavaScript Canvas Integration

#### 2.1 HTML Canvas Setup
```html
<!DOCTYPE html>
<html>
<head>
    <title>MacBoy GameBoy Emulator</title>
    <style>
        #gameboy-screen {
            width: 480px;  /* 3x scaling */
            height: 432px; /* 3x scaling */
            image-rendering: pixelated; /* Preserve sharp pixels */
            image-rendering: -moz-crisp-edges;
            image-rendering: crisp-edges;
            border: 4px solid #2d3748;
            background-color: #9bb33a; /* GameBoy green */
        }
    </style>
</head>
<body>
    <canvas id="gameboy-screen" width="160" height="144"></canvas>
    <script type="module" src="./macboy-web.js"></script>
</body>
</html>
```

#### 2.2 JavaScript Rendering Logic
```javascript
// macboy-web.js
import init, { GameBoyDebugger } from './pkg/macboy_wasm.js';

class MacBoyRenderer {
    constructor() {
        this.canvas = document.getElementById('gameboy-screen');
        this.ctx = this.canvas.getContext('2d');
        this.gameboy = null;
        this.animationId = null;
        
        // Create ImageData for efficient pixel manipulation
        this.imageData = this.ctx.createImageData(160, 144);
    }
    
    async init() {
        await init();
        this.gameboy = new GameBoyDebugger();
        console.log('MacBoy initialized');
    }
    
    renderFrame() {
        // Get the rendered frame from WebAssembly
        this.gameboy.render_frame();
        
        // Get pointer to screen buffer
        const bufferPtr = this.gameboy.get_screen_buffer_ptr();
        const bufferLength = 160 * 144 * 4; // RGBA
        
        // Create a view into WebAssembly memory
        const wasmMemory = new Uint8Array(
            this.gameboy.memory.buffer, 
            bufferPtr, 
            bufferLength
        );
        
        // Copy pixel data to ImageData
        this.imageData.data.set(wasmMemory);
        
        // Render to canvas
        this.ctx.putImageData(this.imageData, 0, 0);
    }
    
    startRenderLoop() {
        const render = () => {
            this.renderFrame();
            this.animationId = requestAnimationFrame(render);
        };
        render();
    }
    
    stopRenderLoop() {
        if (this.animationId) {
            cancelAnimationFrame(this.animationId);
            this.animationId = null;
        }
    }
}

// Initialize and start the emulator
const renderer = new MacBoyRenderer();
renderer.init().then(() => {
    renderer.startRenderLoop();
});
```

### Phase 3: Advanced Rendering Features

#### 3.1 Color Palette Support
```rust
// Add configurable color palettes
pub struct ColorPalette {
    colors: [u32; 4], // RGBA colors
}

impl ColorPalette {
    pub fn classic_green() -> Self {
        ColorPalette {
            colors: [
                0x9BBB0FFF, // Light green
                0x8BAC0FFF, // Medium green  
                0x306230FF, // Dark green
                0x0F380FFF, // Darkest green
            ]
        }
    }
    
    pub fn monochrome() -> Self {
        ColorPalette {
            colors: [
                0xFFFFFFFF, // White
                0xAAAAAAFF, // Light gray
                0x555555FF, // Dark gray  
                0x000000FF, // Black
            ]
        }
    }
}
```

#### 3.2 Enhanced WebAssembly Interface
```rust
#[wasm_bindgen]
impl GameBoyDebugger {
    #[wasm_bindgen]
    pub fn set_color_palette(&mut self, palette_type: &str) {
        let palette = match palette_type {
            "classic" => ColorPalette::classic_green(),
            "monochrome" => ColorPalette::monochrome(),
            _ => ColorPalette::classic_green(),
        };
        self.cpu.mmu.gpu.set_palette(palette);
    }
    
    #[wasm_bindgen]
    pub fn set_scale_factor(&mut self, scale: f32) {
        // Configure rendering scale
    }
}
```

#### 3.3 Performance Optimizations
```javascript
class OptimizedRenderer extends MacBoyRenderer {
    constructor() {
        super();
        this.offscreenCanvas = new OffscreenCanvas(160, 144);
        this.offscreenCtx = this.offscreenCanvas.getContext('2d');
        this.worker = new Worker('./render-worker.js');
    }
    
    renderFrameWorker() {
        // Offload rendering to web worker for better performance
        const bufferPtr = this.gameboy.get_screen_buffer_ptr();
        
        this.worker.postMessage({
            command: 'render',
            bufferPtr: bufferPtr,
            width: 160,
            height: 144
        });
    }
}
```

### Phase 4: Tile and Sprite Debugging

#### 4.1 Tile Viewer
```rust
#[wasm_bindgen]
impl GameBoyDebugger {
    #[wasm_bindgen]
    pub fn get_tile_data(&self, tile_index: u16) -> Vec<u8> {
        // Return 8x8 tile data as RGBA
        let mut tile_data = vec![0u8; 8 * 8 * 4];
        // ... extract and convert tile data
        tile_data
    }
    
    #[wasm_bindgen]
    pub fn get_background_map(&self) -> Vec<u8> {
        // Return 32x32 tilemap indices
        vec![]
    }
}
```

#### 4.2 JavaScript Debug Views
```javascript
class TileViewer {
    constructor(gameboy) {
        this.gameboy = gameboy;
        this.canvas = document.getElementById('tile-viewer');
        this.ctx = this.canvas.getContext('2d');
    }
    
    renderTileSet() {
        // Render all tiles in a grid for debugging
        for (let i = 0; i < 384; i++) { // 384 total tiles
            const tileData = this.gameboy.get_tile_data(i);
            this.renderTile(tileData, i);
        }
    }
    
    renderTile(data, index) {
        const x = (index % 16) * 8;
        const y = Math.floor(index / 16) * 8;
        
        const imageData = new ImageData(new Uint8ClampedArray(data), 8, 8);
        this.ctx.putImageData(imageData, x, y);
    }
}
```

## Implementation Roadmap

### Milestone 1: Basic Display (Week 1-2)
- [ ] Add screen buffer to VRAM structure
- [ ] Implement basic WebAssembly rendering interface
- [ ] Create JavaScript canvas integration
- [ ] Display solid color or test pattern

### Milestone 2: Background Rendering (Week 3-4)  
- [ ] Implement background tile rendering
- [ ] Add tilemap decoding
- [ ] Support scrolling (SCX/SCY registers)
- [ ] Add color palette support

### Milestone 3: Complete Graphics (Week 5-6)
- [ ] Implement sprite rendering
- [ ] Add window layer support
- [ ] Implement proper priority system
- [ ] Add GameBoy timing synchronization

### Milestone 4: Advanced Features (Week 7-8)
- [ ] Add debugging visualizations
- [ ] Implement performance optimizations
- [ ] Add different color palettes
- [ ] Create tile/sprite viewers

## Technical Considerations

### Memory Management
- Use `wasm_bindgen` for safe memory sharing
- Consider using `SharedArrayBuffer` for performance
- Implement double-buffering to prevent tearing

### Performance Optimization
- Render only when display changes
- Use requestAnimationFrame for smooth 60fps
- Consider Web Workers for background processing
- Implement dirty rectangle updates

### Browser Compatibility
- Test across modern browsers (Chrome, Firefox, Safari, Edge)
- Provide fallbacks for older browsers
- Handle different pixel density displays

### Debugging Tools
- Add VRAM viewer for debugging graphics issues
- Implement tile and sprite inspectors
- Create performance profiling tools
- Add save state functionality for debugging

## File Structure Recommendations

```
web/
├── index.html                 # Main HTML page
├── macboy-web.js             # Main JavaScript controller
├── rendering/
│   ├── renderer.js           # Core rendering logic
│   ├── tile-viewer.js        # Tile debugging tools
│   └── performance.js        # Performance monitoring
├── styles/
│   └── gameboy.css          # GameBoy-themed styling
└── workers/
    └── render-worker.js      # Background rendering worker
```

This guide provides a comprehensive approach to implementing GameBoy screen rendering in a web application, from basic pixel display to advanced debugging features.
