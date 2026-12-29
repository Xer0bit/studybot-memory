# Pressure-sensitive detectors and weigh-in-motion (WIM) systems

Source: knowledge/courses/intelligent-solutions-in-transportation-dl/text/IST_Les4.pptx.txt

> A rubber tube is placed on the surface of the road. When the vehicle passes, the air inside tube is pushed away. Air pressure engages the switch.

## Scope note

IST_Les4.pptx.txt is Prof. Ansar Yasar's "Traffic Detectors" deck. Its B–I sections (inductive loop, magnetic/magnetometer, microwave radar, active/passive infrared, ultrasonic, acoustic, video image processors, Bluetooth/WiFi) and the FHWA strengths/weaknesses tables duplicate material already captured in [[traffic-flow-sensors-definition-history-capabilities-and-generic-sensor-system]], [[magnetic-radar-and-infrared-detectors-types-and-capabilities]], [[ultrasonic-acoustic-video-and-bluetooth-wifi-detectors-principles-and-capabilities]], [[traffic-detectors-types-and-technology-trade-offs]] and [[traffic-flow-sensor-technologies-strengths-and-weaknesses-md]] — not re-noted here. This note covers the one section of Les4 not yet captured anywhere: **A. Pressure-sensitive sensors**, including weigh-in-motion (WIM) implementations.

## Summary

Pressure-sensitive sensors detect a vehicle through mechanical force on the road (or platform) surface. The deck lists six sub-types (A.1–A.6), several of which are also used as weigh-in-motion (WIM) technologies to measure axle or vehicle weight while the vehicle keeps moving.

## Key ideas

- **A.1 Mechanical contact plate.** The same pressure principle is "sometimes used to count passengers entering or exiting the board" (i.e., transit boarding counts), not only road vehicles.
- **A.2 Pneumatic tube.** A rubber tube laid on the road surface; a passing vehicle pushes the air inside the tube and the resulting air pressure engages a switch. One tube counts axles; two tubes placed a known distance apart let speed be calculated. Cheap, simple to install and remove, but the tubes wear out and must be changed often; bouncing introduces inaccuracy, and the tubes can influence driver behaviour.
- **A.3 Piezoelectric cable.** Piezoelectric material generates a small electric charge when deformed (if the charge comes from friction, the effect is called triboelectricity instead). The sensor is piezoelectric material inside a coaxial cable embedded in the road surface; a passing axle produces a signal that must be amplified. One cable counts axles; two allow speed measurement. Reliable and not very expensive, but installation needs some intrusion into the road surface.
- **A.4 Capacitance mat (capacitive detector).** Works on a system's ability to store an electric charge; available as a built-in mat.
- **A.5 Bridge WIM systems.** Weight-in-motion implemented via a strain-gauge setup on a bridge structure, i.e. the bridge itself acts as the sensing element.
- Also under WIM: **bending plates** (fitted with strain gauges) and **hydraulic-based load cells** — both measure weight while the vehicle is moving, without needing to stop it.
- WIM as a category groups together: piezoelectric cables, capacitance mats, bridge WIM systems (deformation/strain gauges), bending plates (with strain gauges), and hydraulic-based load cells.

## Definitions

- **Weigh-in-motion (WIM):** a family of pressure-based sensor technologies that measure vehicle or axle weight as the vehicle passes, without requiring it to stop.
- **Piezoelectric material:** a material that generates a small electrical charge when mechanically deformed.
- **Triboelectricity:** the specific case where the electrical charge is produced by friction rather than general deformation.

## Gaps

- Slides 10, 11, 13, 15, 17–18, 20–24 are photos/diagrams of the physical sensors (contact plate, pneumatic tube, piezoelectric cable, capacitance mat, bridge WIM, bending plates) with no accompanying text — appearance and exact mounting are not described in words, only shown.
- The source does not state typical accuracy, cost, or lifespan figures for any of the A-series pressure sensors (unlike the B–I series, which get FHWA strength/weakness tables elsewhere in the deck); only qualitative notes (cheap, wears out, needs intrusion) are given.

## Connects to
- [[traffic-flow-sensors-definition-history-capabilities-and-generic-sensor-system]] - the generic transducer/signal-processing/data-processing model these pressure sensors instantiate.
- [[traffic-detectors-types-and-technology-trade-offs]] - mechanical pressure is one of the physical-phenomenon classes listed there; this note fills in its sub-types.
- [[magnetic-radar-and-infrared-detectors-types-and-capabilities]] - the intrusive (pavement-cut) installation trade-off recurs for piezoelectric cable and bridge WIM.

## Review
1. Name the six pressure-sensitive sensor sub-types (A.1–A.6) and say which are used as WIM systems.
2. Why can two pneumatic tubes (or two piezoelectric cables) measure speed, when one tube/cable can only count axles?
3. What is the difference between a piezoelectric and a triboelectric signal source?
4. Which pressure sensor is also applied to count transit boardings and alightings rather than axle passages?
