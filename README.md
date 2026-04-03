# TP3

Embedded Rust project for the ENSEA board based on STM32L476RG.

## Contents

- Board Support Package in `src/bsp-ensea.rs`
- Reusable bargraph driver in `src/bargraph.rs`
- Demonstration binary in `src/bin/bargraph_example.rs`

## Bargraph Demo
The bargraph driver is generic and reusable. It receives the LED pins from the BSP and turns on a number of LEDs proportional to a value inside a configurable range.

This screenshot shows the bargraph example running on the board:
![Bargraph demo](screenshots/Bargraph.png)
