# Ultrasonic, acoustic, video and Bluetooth/WiFi detectors: principles and capabilities

Source: knowledge/courses/intelligent-solutions-in-transportation-dl/text/3-Traffic Detectors(1).pptx.txt

> F	Ultrasonic sensors   Ultrasonic sensors transmit pressure waves of sound energy at a frequency between 25 and 50 kHz, which are above the human audible range

## Summary
This chunk covers ultrasonic sensors (pulse and continuous wave), passive acoustic array sensors, video image processors and Bluetooth/WiFi detectors. It explains how each detects vehicles, what parameters it gives and how it is set up.

## Key ideas
- Ultrasonic sensors transmit sound pressure waves between 25 and 50 kHz, above the human audible range (113).
- Temperature change and extreme air turbulence may affect ultrasonic performance; some models have built-in temperature compensation (116, 117).
- Large pulse repetition periods may degrade occupancy measurement on freeways at high vehicle speeds, because too few pulses are transmitted and reflected while the vehicle is in the detection zone (118).
- Most ultrasonic sensors use pulse waveforms and provide vehicle count, presence and occupancy (120).
- Pulse-shape waveforms measure distance to road and vehicle surfaces by detecting the reflected portion of transmitted energy within the transmitter's beam width (121).
- A measured distance other than that to the background road surface is interpreted as a vehicle presence (122).
- Received ultrasonic energy is converted to electrical energy and analysed by signal processing electronics, either collocated with the transducer or in a roadside controller (123, 124).
- Two closely spaced incident beams allow speed to be calculated from the time the vehicle crosses each beam (125).
- The range-measuring ultrasonic sensor transmits pulses of width between 0.02 and 2.5 ms with repetition period typically 33 to 170 ms (127).
- The sensor measures the time for the pulse to reach the vehicle and return to the transmitter (128).
- The receiver is gated on and off with a user-adjustable interval to separate pulses reflected from the road surface from those reflected from vehicles (129).
- Constant frequency (continuous wave) ultrasonic sensors measure speed using the Doppler principle (130).
- The Doppler sensor detects a vehicle passage by a shift in the frequency of the received signal (133).
- An increase in sound energy in the detection zone is recognised by the signal processing algorithm and generates a vehicle presence signal; sounds outside the zone are attenuated (135, 136).
- Video cameras were introduced for roadway surveillance to transmit CCTV imagery to a human operator for interpretation (139).
- Present-day traffic managers use video image processing (VIP) to automatically analyse the scene and extract traffic surveillance and management information (140).
- A VIP system typically consists of one or more cameras, a microprocessor-based computer for digitising and analysing imagery, and software for interpreting images and converting them into traffic flow data (141).
- A VIP can replace several in-ground inductive loops, provide detection across several lanes and perhaps lower maintenance costs (142).
- VIPs can scan wide areas and are suitable for spatial traffic flow parameters like density, queuing and speed profiles (143).
- VIPs are applied as automatic incident detectors and widely as automatic licence plate reading, including plates indicating hazardous materials (144).
- VIP implementations include readers (OCR-based), static point detectors, tracking systems and spatial analysis systems (144).
- Licence plate recognition involves image segmentation/character box and character recognition (145, 146).
- Vehicle detection uses background frame differencing; VIPs also support 2D vehicle classification and 3D spatial traffic flow analysis (147, 148, 149).

## Formulas and rules
- Speed from two beams: speed = beam separation distance / time to traverse the beams (126).

## Connects to
- [[Traffic flow sensors: definition, history, capabilities and generic sensor system]] - these detector types are concrete instances of the generic sensor system.

## Open questions
- UNCLEAR: sentence 152 gives "50% of all passing vehicles" but the preceding figure is cut off ("appr"), so the exact share cannot be confirmed.
- UNCLEAR: sentence 150 has only a heading with no content.
- UNCLEAR: what "user-adjustable interval" values are typical for the receiver gating is not stated.

## Review
- [ ] How does a pulse ultrasonic sensor distinguish a vehicle from the bare road surface?
