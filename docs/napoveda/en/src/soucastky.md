# Components

Components are grouped in the Shift+A menu and in the Component library. This chapter covers inputs, gates and outputs; flip-flops and function blocks have their own chapters.

| Component | Symbol | Function |
| --- | --- | --- |
| Switch | square with 0 or 1 | input 0 or 1; toggled by a click in simulation, by a double-click in edit mode |
| Push button | – | input, 1 only while pressed; in edit mode pressed by the second press of a double-click |
| Constant 0, Constant 1 | – | fixed logic value |
| Supply VCC | line with a bar and the text VCC | logic 1 with a power symbol |
| Ground GND | ground symbol (three shortening lines) | logic 0 with a ground symbol |
| Clock generator | square wave | regular clock signal 0.1–100 Hz (see [Sequential circuits](sekvencni-obvody.md)) |
| BUF | [1] | buffer |
| NOT | [1] with polarity indicator | inverter |
| AND | [&] | 1 when all inputs are 1 |
| OR | [≥1] | 1 when at least one input is 1 |
| NAND, NOR | [&], [≥1] with polarity indicator | negated AND, negated OR |
| XOR | [=1] | 1 for an odd number of ones |
| XNOR | [=1] with polarity indicator | negated XOR |
| LED | circle | output, lit at 1; shows a letter for X or Z |
| LED (anode, cathode) | circle with a diode symbol | lit at A = 1 and K = 0 (see below) |

## VCC and GND supply

The **VCC** and **GND** symbols give a fixed 1 and 0 just like the constants, but they look like the supply in electrical schematics. Connect each symbol to the pin that needs it; there is no need to run supply wires across the whole schematic. The symbols get no automatic label and rotate with the R key like other components.

When a net is connected to VCC (or Constant 1) and to GND (or Constant 0) at the same time, it is a **power short**. The value of the net is X, its wires are highlighted in red, and the schematic and the status bar show the message “Power short”. The message also appears when the short is inside a subcircuit.

## LED colour and two-pin LED

In Properties or in the context menu (right button → **Colour**) you choose the LED colour: red, green, yellow, blue or white. The colour is appearance only – it does not change the simulation. It is handy for a traffic light or to tell outputs apart. An unlit LED has a dark shade of its colour, so the colour is recognisable even when it is off.

The **Pins** option switches between an LED with one pin (an input, as before) and an **LED with two pins – anode A** (left) **and cathode K** (right). Such an LED lights only at A = 1 and K = 0, i.e. when “current flows” from the anode to the cathode – just like a real diode. With X or Z on any pin it stays dark. You can also add it directly from Shift+A → Outputs → **LED (anode, cathode)**. It is useful for matrix circuits, where an LED lights up by a combination of a row and a column.

A two-pin LED is **not a circuit output**: it is not included in the truth table or in the pins of a subcircuit. You can add it to the timing diagram – it shows whether it is lit. A file with a two-pin LED opens in LogicFlow 0.4 and later; older versions do not show the colour (the LED is red).

Gates have 2 to 8 inputs, set in Properties. The seven-segment and hex displays are described in [Function blocks and displays](funkcni-bloky.md).

## Buses, splitter, merger and tri-state driver

A **bus** is a wire that carries several bits at once (1 to 64). You do not set the width of a wire – it follows from the pins the wire is connected to; a pin without a bus has width 1. A bus is drawn with a **thicker line** and the middle of the longest wire of the net shows its value in hexadecimal (when zoomed in enough). A group of four bits with an undefined bit is written **X**, a group of only Z is written **Z**. The colour of the line follows the bits: all 0, all 1, undefined (X), Z; mixed 0 and 1 use the colour of 1. The Properties of a selected wire show the value with the width, e.g. `0xA5 (8 b)`.

You find the components in Shift+A → **Buses**:

| Component | Pins | Description |
| --- | --- | --- |
| Bus splitter | 1 input, outputs per group | splits a bus into groups of bits |
| Bus merger | inputs per group, 1 output | joins groups of bits into a bus |
| Tri-state driver | D, EN → Y | passes D at EN = 1, the output is disconnected (Z) at EN = 0 |

For the splitter and the merger you write the **groups as a list of widths from the lowest bit** in Properties, e.g. `4, 4` (eight bits into the low and high nibble) or `1, 7` (branching off bit 0). There are at most 32 groups and the widths add up to at most 64. For the tri-state driver you set a width of 1 to 64 bits.

When pins of **different widths** meet on one net, it is a wiring error: the wires of the net are highlighted in orange, the net has the value X and the wire’s Properties show a message. When two drivers on one net push **0 against 1** on the same bit (a collision), that bit is X and the wires are highlighted in red. A tri-state driver that is switched off causes no collision because its output is Z.

The interface of a subcircuit is only 1 bit wide for now; a bus cannot be wrapped into a subcircuit without a width disagreement. The number input, hex keypad, probe and the timing diagram with a bus will arrive in the next parts of version 0.5. A file with bus components opens in LogicFlow 0.5 and later.

## Number input, hex keypad, hex display and probe for buses

Four elements enter and show whole numbers on a bus. You find them in Shift+A: **Number input** and **Hex keypad** in the Inputs category, **Hex display (bus)** and **Logic probe** in the Outputs category.

- The **number input** has one output Y of 1 to 64 bits and shows its number in hexadecimal on the symbol. In simulation mode just click it (double-click in edit mode) and a window for entering the number opens: `0xA5` in hexadecimal, `0b10100101` in binary or `165` in decimal. You can also set the number and the width in Properties. Bits above the chosen width are dropped.
- The **hex keypad** has sixteen keys 0 to F. In simulation a key is pressed by clicking and stays pressed while you hold the mouse button. Output **Y** (4 bits) carries the code of the last pressed key and keeps it after release; output **K** is 1 only while a key is held down.
- The **hex display (bus)** has one input D of 1 to 32 bits (the width and the side of the pin are set in Properties) and shows as many hexadecimal digits as there are groups of four bits. An undefined group is shown as **X**, a group of only Z as **Z**. The original hex display with four pins stays.
- The **logic probe** has one input of 1 to 64 bits and shows the value in hex and in binary (binary up to 16 bits). The colour follows the bits as with a bus.

The width of a display or probe input must match the bus it is connected to; otherwise it is a width error (see above). These elements are not part of a subcircuit interface or of the truth table. A file with them opens in LogicFlow 0.5 and later.

## Standard symbols

Gate symbols follow IEC 60617-12 (rectangular symbols with &, ≥1, =1, 1). Negation is shown by the **polarity indicator**, a small right triangle on the pin.

## American symbols

**View → Symbols** switches to American distinctive-shape symbols (ANSI/IEEE Std 91): AND as a “D”, OR as a shield, negation as a bubble. The choice is stored on your computer only, not in the circuit file; a circuit opened elsewhere is shown according to the settings there.

> **Coming soon:** ROM, RAM and EEPROM memories and 74xx chips. The Component library already lists them as upcoming items.
