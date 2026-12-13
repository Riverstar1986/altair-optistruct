<h1 align="center">Altair Optistruct - Structural FEA and Optimization Solver on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-e11d48?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Altair Optistruct - topology optimization, composite modeling, nonlinear contact, FEA solver</i></p>

<p align="center"><img src="./assets/cover.png" alt="Altair Optistruct on Windows, reference page banner" width="100%"></p>

<h2 align="center">Click to Install</h2>

<p align="center">
  <a href="https://riverstar1986.github.io/altair-optistruct/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Altair Optistruct

Altair Optistruct is a finite element analysis and structural optimization solver from Altair Engineering, run through HyperWorks on Windows. It handles linear and nonlinear structural simulation, topology and topography optimization, composite layup modeling, and contact analysis for design studies.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | 4-core x86-64 | 16-core x86-64 with AVX2 |
| RAM | 16 GB | 64 GB or more |
| GPU | OpenGL 3.3 capable | Certified OpenGL workstation card |
| Storage | 50 GB free SSD space | 250 GB NVMe SSD |
| Solver | 4 GB scratch disk per run | Dedicated scratch volume, 100 GB+ |

## Recipes

### Recipe 1: Run a topology optimization on a bracket

Set up a baseline bracket model and let Optistruct suggest material layout.

1. Open the model in HyperMesh and assign a design and non-design region under the Optimization panel.
2. Create a topology response with volume fraction as the objective and compliance as the constraint in the Optimization Setup dialog.
3. Export the deck as `bracket_opt.fem` and submit it through the Optistruct solver profile.
4. Load `bracket_opt_des.h3d` in HyperView to view the density results.

**Gotcha:** The design region needs a fine enough mesh, otherwise the optimizer returns chunky, unmanufacturable density fields.

### Recipe 2: Set up a composite layup with PCOMPG

Model a laminated panel and verify ply stress output.

1. Define each ply as a PSHELL or PCOMPG card in the Property editor, entering thickness, material ID, and orientation angle.
2. Create the MAT8 orthotropic material with E1, E2, NU12, and G12 values from your datasheet.
3. Add a STRESS case control request and select the plies you want reported.
4. Submit the run and check per-ply stress in HyperView's composite viewer.

**Gotcha:** Ply angles are relative to the element coordinate system, so verify your shell normals before trusting any 45 degree definition.

### Recipe 3: Configure nonlinear contact between two parts

Define a surface-to-surface contact pair for a press-fit assembly.
​
1. Create a contact surface on each part with the Contactsurf panel and confirm the normals point toward each other.
2. Add a CONTACT card under the Contact Pair dialog, selecting the master and slave surfaces.
3. Set friction coefficient and initial clearance in the contact property, then assign a large displacement NLPARM.
4. Run the deck and inspect contact pressure in HyperView along with convergence in the `.out` file.

**Gotcha:** Swapping master and slave surfaces on a curved pair can flip contact detection and stall convergence.

### Recipe 4: Set up a modal frequency response run

Extract natural frequencies and confirm the first bending mode.

1. Add an EIGRL card in the subcase with the number of modes you need.
2. Request displacement and grid point stress output in the case control section.
3. Submit the deck and open the `.h3d` result to check the mode shapes in HyperView.
4. Compare the first mode against a hand calculation or a simpler beam model.

**Gotcha:** Free-free models return six rigid body modes near zero hertz, so constrain the model before reading the elastic modes.

### Recipe 5: Run a linear static analysis with a pressure load

Apply a pressure to a shell surface and check stress and displacement.

1. Create a PLOAD4 or PLOAD card on the shell elements with the pressure magnitude and direction.
2. Add SPC constraints on the mounting holes and a LOAD subcase referencing the pressure load.
3. Set SPC and FORCE output requests, then submit the run.
4. Review von Mises stress and displacement contours in HyperView.

**Gotcha:** PLOAD4 applies pressure per element face, so mixed shell and solid meshes need separate load cards.

### Recipe 6: Restart an interrupted optimization run

Recover a topology run that stopped before reaching convergence.
​
1. Confirm the previous run wrote `.rst` and `.des` restart files to the working directory.
2. In the Optistruct command line, add the `restart` keyword and point to the saved run directory.
3. Resubmit the deck without changing the design space or the mesh.
4. Monitor the iteration counter in the `.out` file to confirm it resumes where it stopped.

**Gotcha:** Any change to mesh, properties, or design variables invalidates the restart and forces a clean run.

## FAQ

### Can Optistruct run composite optimization with ply drop-offs?

Yes. Use the PCOMPG card with a topology or free-size design variable on ply thickness, then let the optimizer remove plies below the minimum thickness threshold.

### How do I check why a nonlinear run failed to converge?

Open the `.out` file and look for the last converged increment, then check the contact and material cards in that region. Reducing the initial time step in NLPARM often resolves the stall.

### Does Optistruct support axisymmetric models?

Yes. Set the analysis type to axisymmetric in the case control and define the model in the XZ plane with the axis of symmetry along Z.

### Can I run Optistruct decks from a batch script on Windows?

Yes. Call `optistruct.bat` with the input deck as an argument, set the scratch directory through the `-scratch` flag, and capture the return code for automation.

## Notes

Altair Optistruct and HyperWorks are trademarks of Altair Engineering, Inc. This page is an independent reference for Windows users and is not published by Altair. Solver behavior, menu names, and file formats can differ between release versions, so confirm details against the documentation shipped with your licensed install.

<!-- m:47506d2a4e -->

