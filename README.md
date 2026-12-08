# Term3D
Quickly view .obj meshes in your terminal.

## Installation
To build the binary (it will end up at target/release/term3d), you can either use Nix to have an isolated Cargo version or just use an unpinned Cargo version.

### With Nix
Prerequisites: The [Nix](https://nixos.org/) package manager
```bash
git clone https://github.com/pewguin/terminal-3d-renderer.git
cd terminal-3d-renderer
nix develop
cargo build --release
```

### With Cargo
Prerequisites: The [Cargo](https://rust-lang.org/tools/install/) package manager
```bash
git clone https://github.com/pewguin/terminal-3d-renderer.git
cd terminal-3d-renderer
cargo build --release
```

## Usage
Running the binary will bring you to the term3d interface, where you can type commands to manipulate opened meshes. Enter completes a command, and q exits immediately.  
To open a new mesh, use the `o` (open) command. It accepts a path directly following it.  
To manipulate the mesh, use the `t` (transform) command. Its grammar looks like this:  
```t[action][axes][amount]```  
The action can be `m` to translate the mesh, `r` to rotate it, or `s` to scale it. Axes are any combination of `x`, `y`, and `z`, which are the axes the transformation will act on. Positive Z is forward, positive X is right, and positive Y is up. The amount is a number that scales the transformation. For translation its in the units of the mesh, rotation is in radians, and scaling is a factor.  
The transform command can also be followed up with an interpolation mode. It defaults to an instantaneous transformation. Adding `l` will perform a linear interpolation over an amount of seconds, which directly follows the `l`. Adding `c` will perform a continuous transformation.  
The transform command targets the first mesh added by default, at index 0. Prefixing the command with an index makes it target other meshes.  
The `s` (select) command allows the default target of the transform command to be changed. The new default should come before the `s`.  

### Examples
To open a mesh at `assets/torus.obj`:  
```oassets/torus.obj```  
To translate the selected mesh +3 units on the z axis and +3 units on the x axis:  
```tmzx3```  
To rotate a mesh continuously around the z axis at 2 radians/sec:  
```trz2c```  
To move a mesh +3 units on the Y axis over 4 seconds:  
```tmy3l4```  
To select the 3rd mesh opened:  
```2s```  
To translate the 2nd opened mesh +2 units on the x axis without changing the default target:  
```1tmx2```  

### Mesh format
The program supports triangle-only .obj files, and ignores any material information. To export a blender mesh to be readable to this program, ensure the triangle-only option is selected, disable material information, and ensure it is indexed.

## Implementation details
Runs on the CPU on one thread. Updates the visual 60 times per second. Uses braille characters for details smaller than a pixel.

