# traffic-flow-sensor-technologies-strengths-and-weaknesses.md

Source: https://bb.uhasselt.be/ultra/courses/_21008_1/file/_718522_1?courseId=_21008_1

> Provides best accuracy for count data as compared with other commonly used techniques

# Traffic Flow Sensor Technologies: Strengths and Weaknesses

## Sensor capabilities to look for
- Counting (axle, vehicle)
- Detection of presence / of moving vehicles
- Speed and weight measurement
- Classification (length, height, weight, axles; also special classes like emergency vehicles)

## Classification by physical phenomenon
- Mechanical pressure, sound (acoustic), opacity (optical/IR/video), geomagnetism (magnetometers), reflection of transmitted energy (laser radar, ultrasonic, microwave radar), electromagnetic induction (inductive loops), vibration.

## Inductive loops
- Mature, well-understood; provide volume, presence, occupancy, speed, headway, gap.
- Insensitive to rain, fog, snow; best count accuracy — "> - Provides best accuracy for count data as compared with other commonly used techniques"
- Weaknesses: require pavement cut, lane closure for installation/maintenance, subject to traffic/temperature stress, multiple loops usually needed.

## Magnetometer / magnetic coil
- Less susceptible to traffic stress; usable where loops are infeasible (bridge decks); some transmit via RF.
- Weaknesses: pavement cut or boring required; cannot detect stopped vehicles without special processing.

## Microwave radar
- Insensitive to inclement weather at short ranges; direct speed measurement; multiple-lane operation.
- Weakness: CW Doppler sensors cannot detect stopped vehicles.

## Infrared (active/passive)
- Active: multiple beams for position, speed, class; multiple lanes.
- Weaknesses: affected by fog/blowing snow; lens cleaning requires lane closure; passive models reduced sensitivity in heavy rain/snow/fog.

## Ultrasonic & acoustic
- Ultrasonic: multiple lanes, over-height detection; affected by temperature/turbulence.
- Acoustic: passive, insensitive to precipitation, multiple lanes; cold temperatures may affect counts.

## Video processing
- Monitors multiple lanes/zones, easy to add zones, rich data, wide-area detection.
- Weaknesses: lens cleaning/lane closure, weather and shadows/occlusion issues, needs street lighting at night, 9–15 m mounting height, sensitive to wind/vibration.

**Takeaway:** no single sensor is best everywhere — choose by application (counting vs presence vs speed), environment, and installation/maintenance cost.
