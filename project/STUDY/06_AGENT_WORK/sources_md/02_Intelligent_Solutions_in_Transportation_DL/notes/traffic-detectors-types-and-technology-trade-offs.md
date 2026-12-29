# traffic-detectors-types-and-technology-trade-offs

Source: https://bb.uhasselt.be/ultra/courses/_21008_1/file/_718522_1?courseId=_21008_1

> Traffic Flow Sensor s B Inductive loop Flexible design to satisfy large variety of applications

# Traffic Detectors – Types and Trade-offs

## Classification of traffic flow sensors (by physical phenomenon)
- Mechanical pressure (pneumatic/electrical pulse), sound (acoustic), opacity (optical, infrared, video), geomagnetism (magnetometers), reflection of transmitted energy (laser radar, ultrasonic, microwave), electromagnetic induction (inductive loops), vibration (triboelectric, seismic, inertia-switch).

## Sensor capabilities that matter
Counting (axle/vehicle), presence, moving detection, speed, weight, heat, classification (length, height, weight, axles, special classes).

## Main technologies and their trade-offs (FHWA/US DOT)
- **Inductive loop**: flexible, mature, gives volume/presence/occupancy/speed/headway/gap; best count accuracy, robust in bad weather. Weaknesses: needs pavement cut, lane closure for install/maintenance, loops stressed by traffic and temperature, multiple loops usually needed.
- **Magnetometer / magnetic coil**: can be used where loops are infeasible (bridge decks), wireless RF models; still needs pavement cut or boring; cannot detect stopped vehicles without special layouts.
- **Microwave radar**: direct speed measurement, multi-lane, weather-insensitive at short range; CW Doppler cannot detect stopped vehicles.
- **Active infrared**: multiple beams for position/speed/class, multi-lane; affected by fog (<6 m visibility) and blowing snow; lane closure for lens cleaning.
- **Passive infrared**: multi-zone speed measurement; reduced sensitivity in heavy rain/snow/dense fog; some models not for presence detection.
- **Ultrasonic**: multi-lane, over-height detection, large Japanese experience; sensitive to temperature/turbulence; long pulse periods degrade occupancy at speed.
- **Acoustic**: passive detection, insensitive to precipitation, some multi-lane; cold affects count accuracy; some models poor in stop-and-go traffic.
- **Video image processing (VIP)**: monitors multiple lanes/zones, easy to modify zones, rich data, wide-area detection; used for automatic incident detection and licence plate reading; affected by weather, shadows, occlusion, lighting changes; needs 9–15 m mounting height and street lighting at night.
- **Bluetooth/WiFi detectors**: estimate travel time and flow by detecting mobile devices in a share of passing vehicles.

## Key definition
A traffic flow sensor is a device that indicates the presence or passage of vehicles and provides data that supports traffic management. The first sensor (1928, Philadelphia) was a microphone on a pole switching a traffic light — an early passive acoustic sensor.

## Exam focus
Understand functionality, accuracy, reliability, strengths/weaknesses and costs (purchase, installation, maintenance, removal) of each technology rather than deep technical details.
