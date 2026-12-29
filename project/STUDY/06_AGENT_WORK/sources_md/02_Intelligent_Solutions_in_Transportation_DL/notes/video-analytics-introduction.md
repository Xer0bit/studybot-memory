# Video analytics: detection, tracking and the calibrated ground plane

Source: knowledge/courses/intelligent-solutions-in-transportation-dl/text/Video_Analytics_Introduction.pptx.txt

> Tracks connect detections using a road-user ID IDs can change or fragment, causing count errors The same ID crossing a line can produce one count

## Summary
A short pre-workshop deck that decomposes a video-analytics tool into four components: object detectors, object tracking, a bird's-eye-view (BEV) map, and counting/observation zones. Its argument is that counts and speeds are the output of a chain in which each link can fail — a detector can misclassify, a track ID can fragment, a calibration can be wrong — so any single number needs a stated error source. It sets up the two measured investigations in the Hasselt session: traffic flow and composition, and pedestrian activity at a crossing.

## Key ideas
- The tool has four main components, and each is a separate source of error: **object detectors**, **object tracking**, the **BEV map**, and **counting and observation zones**.
- The detector's output is a triple: **road-user class**, **location** and **confidence**. It does not output counts, flows or delays — those are constructed downstream.
- Detection is per-frame and per-object; nothing in a detector links the same cyclist across consecutive frames.
- Tracking exists to connect observations across frames. A track assigns a road-user ID to a sequence of detections, so that one object is counted once.
- Track identity is unstable in practice: IDs can **change** (the tracker loses and re-acquires the object as a new ID) or **fragment** (one continuous movement split into two IDs). Both inflate counts; a track that switches ID mid-crossing can be counted twice.
- Counting is therefore an ID-event rule, not a pixel rule: the deck's example is that a single ID crossing a line produces one count. The corollary is that two IDs crossing the same line produce two counts even if only one person passed.
- The camera view is not the measurement space. A **road-contact point** (where the vehicle or person touches the ground) is mapped onto a **calibrated ground plane**, converting image pixels into ground coordinates in metres.
- Everything metric depends on that calibration: distance and speed estimates are affected by perspective, calibration error and track instability. A speed estimate is thus a derived quantity with three stacked error sources, not a measurement.
- The BEV map is what makes zones and lines geometric objects with real dimensions, rather than painted regions on an image.
- The workshop uses the same tool for two different questions: **Case A** traffic flow and composition, **Case B** pedestrian activity at the crossing. Both use lines, zones, histograms and exported events.
- The task framing is explicitly engineering, not software: calculate, check, interpret, and report limitations.
- The source URL printed on the deck (imobwww.uhasset.be/labs/object-detection) is garbled in the extraction and should not be cited as-is.

## Definitions
- **Object detection:** per-frame identification of a road user, giving class, location and a confidence value.
- **Object tracking:** linking detections across successive frames so that one physical road user carries one consistent ID.
- **Track ID:** the identifier assigned to a tracked object; its stability determines whether counts are one-per-object or one-per-fragment.
- **Road-contact point:** the point where a road user touches the ground, used as the anchor for mapping into ground coordinates.
- **Calibration:** the transformation from image pixels to ground coordinates in metres, via a calibrated ground plane.
- **BEV (bird's-eye-view) map:** the top-down ground-plane representation on which distances, zones and count lines are defined.
- **Count line:** a virtual line across a movement; a crossing event by a track generates a count of that road-user class in that direction.
- **Observation zone:** a polygonal area on the ground plane in which entries, exits and dwell times are recorded per track.

## Gaps
- Slides 1–3 are diagram-only: no detector architecture, model type, input resolution, latency or accuracy figures are given.
- No numerical accuracy is stated for detection, tracking or speed estimation; the deck names error sources but quantifies none.
- The relationship between confidence thresholds and missed/false detections is mentioned only as "confidence", without a decision rule.

## Connects to
- [[work-session-2-video-analytics-assessment]] - the measured exercise built on this pipeline: count lines, composition, zones, validation.
- [[traffic-detectors-types-and-technology-trade-offs]] - video image processing as a detector family, with its weather, occlusion and mounting-height weaknesses.
- [[ultrasonic-acoustic-video-and-bluetooth-wifi-detectors-principles-and-capabilities]] - the wider detector comparison this tool belongs to.
- [[introduction-to-ist]] - video analytics is the "Information" stage of the problem–information–action–outcome chain.

## Review
1. Name the four components of the video-analytics tool and the three outputs of a single detection.
2. Why does an unstable track ID produce a count error, and in which two ways does instability appear?
3. What has to be true before a pixel measurement becomes a distance in metres?
4. Which three factors degrade distance and speed estimates, according to the deck?
5. Why can a correct count for an exported dataset still be a wrong traffic finding?
6. Which case in the workshop measures composition, and which measures activity in an area?
