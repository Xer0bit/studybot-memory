# Magnetic, radar and infrared detectors: types and capabilities

Source: knowledge/courses/intelligent-solutions-in-transportation-dl/text/3-Traffic Detectors(1).pptx.txt

> C	Magnetic sensors Magnetic sensors  are  passive devices  that detect the presence of a ferrous metal object through the perturbation (magnetic anomaly) they cause in the Earth’s magnetic field

## Summary
This chunk covers magnetic sensors, microwave radar (CW, FMCW, pulse) and infrared sensors (active/laser, passive), plus more detail on inductive loops. For each it gives the working principle and what traffic parameters it can measure.

## Key ideas
- Inductive loops: many sizes/shapes depending on purpose (bicycles, axle counters, cars, trucks, busses, presence); 1.5m x 1.5m is a common standard.
- Loops are mature, well-understood; modern detectors self-calibrate and compensate environmental changes.
- Loops installed close together influence each other, so different oscillator frequencies must be used.
- Magnetic sensors are passive: they detect ferrous metal via the perturbation (magnetic anomaly) in Earth's magnetic field.
- Two magnetic types: two-axis fluxgate magnetometer, and magnetic detector (induction/search coil magnetometer).
- Magnetic detectors are inserted horizontally below the road and give passage data only - not occupancy or presence.
- Microwave: wavelength usually 1-30 cm, frequency 1 GHz to 30 GHz.
- CW radar uses the Doppler Effect; detects passage, count and speed but cannot detect stopped vehicles or distance.
- FMCW radar detects presence and passage, stopped vehicles, lane occupancy, count, speed, vehicle length (length bins).
- Pulse radar: time between transmission and reception gives the distance.
- Laser scanners scan one/two lanes or use fixed beams; modern sensors give 2D/3D imagery for vehicle classification, used on toll roads.
- Infrared is sensitive to weather (fog, heavy rain, snow can interrupt the beam); lenses must be protected from dirt; active infrared can also transmit traffic information to drivers.
- Passive infrared transmits no energy; detects energy emitted by vehicles/road/objects and atmosphere-reflected energy. Developed for military night vision; used to detect overheated vehicles.

## Definitions
- **Magnetometer:** two-axis fluxgate magnetometer; detects changes in vertical and horizontal components of Earth's magnetic field produced by a ferrous vehicle.
- **Magnetic detector:** induction or search coil magnetometer; measures distortion in magnetic flux lines induced by a moving ferrous vehicle.
- **Radar:** acronym for RAdio Detection And Ranging; "a device for transmitting electromagnetic signals and receiving echoes from objects of interest (targets) within its volume of coverage".
- **Doppler Effect:** the frequency change of the reflected signal.
- **FMCW:** frequency modulated continuous wave.
- **Passive infrared:** sensors that transmit no energy of their own.

## Formulas and rules
- c = f x lambda
  - c = speed of electromagnetic waves (3 x 10^8 m/s)
  - f = frequency
  - lambda = wavelength

## Connects to
- [[Traffic flow sensors: definition, history, capabilities and generic sensor system]] - continues the sensor technology overview.
- [[traffic-flow-sensor-technologies-strengths-and-weaknesses]] - these detector types feed into the strength/weakness comparison.

## Open questions
- UNCLEAR: unit "0.85 mm" for active infrared wavelength looks odd for near infrared; check the source.
- UNCLEAR: "the transmitted beam of inexpensive radar is not narrow enough" - which radar type is meant?

## Review
- [ ] Which radar type can detect stopped vehicles and lane occupancy, and which cannot?
