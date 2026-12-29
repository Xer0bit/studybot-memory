# Lesson 1 - Introduction to IST

**Course:** Intelligent Solutions in Transportation_DL, 2026-2027
**Source:** recorded lecture, `Les1_Introduction_to_IST` (about 11,000 words)
**Use:** the definition of "intelligent", the five functional areas, and the congestion argument that frames the course.

## Course mechanics

A block or quarter course: teaching ends in October, the exam follows in November. No textbook, so slides, class notes, discussions and practical sessions are the material.

- Teaching team: the professor (technology focus, responsible for ITS within IMOB, transcribed "IMUB" and "iMob", the transportation research institute), a colleague who will come once, and Satreya (also transcribed "Satire"), PhD student and course assistant. Practical and assignment questions go to the assistant first, with the assistant copied on email; allow two to three working days.
- Practical session on 13 October with the assistant, using an in-house simulation tool. SUMO (Simulation of Urban MObility) was dropped as the course became denser. Half of the 12 October class explains the exercise.
- One assignment: teams of two to four, mixed by background and country. Individual work only by approval, which regular students do not get; distance learning students work alone. Topic by 19 October, presentation 26 October, in class or pre-recorded with voiceover, with an international view.
- Two guest speakers, industry or academia. Slides go up at least a day before the lecture.

## What "intelligent" means

The word is one of the most abused in transportation. It is subjective, personal and problem oriented, and no global solution fits all: a vehicle that is perfect for one person can be hated by another, which is why psychology matters in this field. The term used is **context aware solutions**.

The chain runs in four steps:

1. **Entities**: people, vehicles, environmental conditions.
2. **Data about those entities**.
3. **Analysis and action** on that information.
4. **An outcome** that makes life easier, safer, more coordinated or more informed for a driver, a vehicle or a passenger.

Two principles underpin it: provision of the **right information**, and **coordination**, meaning passing information to another entity at the right point in time, across all modes from walking to hyperloop.

Intelligence here does **not** require human-like intelligence, which is very difficult. The aim is to approach human intelligence and ease human operations. **ADAS** (advanced driver assistance systems) are the model: the car slows down and alerts a distracted driver who is too fast and closing on another vehicle. The human is assisted, not removed. The mirror case is the instrumented vehicle at IMOB, built with a technology partner, which automates the driving examination to remove examiner bias, since some examiners are easier and others more aggressive.

## Autonomy, trust and the ethical wall

The direction is **level 4 and level 5** autonomy, semi-autonomous then fully autonomous, driverless. As a student he was told it was four or five years away; it is still not here in general use. Leuven ("luvin") runs a fully autonomous dedicated public bus from WeRide, a Chinese company, for smaller connectivity; an earlier public-domain deployment in Limburg failed for lack of public interest.

The binding constraint is the **human factor**: the anxiety of sitting in something you do not control. Riding the fully autonomous shuttles in San Francisco ("Vemos") he felt the thing would hit something. The hardest thing to convince is the human being.

Then the **ethical dilemma**, flagged but not resolved here. A vehicle must cross a zebra crossing and can only hit a dog or a human; then an elderly person or a young person. Germany is attempting to build ethical models, one line of which requires calculating the socioeconomic value of life first, which can conclude that killing the owner is optimal. His inference: deployment may have to stay in controlled environments until billions of kilometres have been driven.

## Congestion as the framing problem

Congestion is the entry point because it causes economic losses for users, traffic delays, a discomfort factor in the daily commute, safety risk and environmental harm. Three kilometres across central Jakarta took more than two hours by taxi.

Three strategic options exist:

1. **Build.** New links add physical capacity, but land and landscape limit it, and cost is about **1 to 10 million dollars per lane mile**.
2. **Reduce traffic** through travel demand management or alternative modes, which depends on whether people have a choice. Social factors matter: excellent transit exists in some cities and people still drive, and cycling in Kuala Lumpur carries a social anxiety that cycling in Belgium does not.
3. **Use existing infrastructure better.** The ITS option, a mix of all three, limiting expansion.

The argument is capacity arithmetic. A road has a nominal full capacity, but **effective capacity** is eaten by incidents and accidents, work zones (Caltrans: **20 percent** of highways are always under construction), weather, special events and disasters, and periodic events such as car-free Sundays. What remains is a small share of the whole.

ITS tries to control, reduce, learn about and predict those anomalies so users can be informed, avoid the problem or change mode. The loop is **detect, coordinate, act, review**, automated as far as possible. The traffic control centre is the image: a room of screens covering every intersection, once staffed by hundreds of operators, now increasingly automated. The contrast is the old **TMC** (traffic message channel, transcribed "PMC") radio bulletin, which failed because it was not real time: by the time you hear it you are already at the incident.

The Hasselt free bus case shows the intelligence and the trap together. Free service for everyone, not only residents, shifted people out of cars and worked; ten years on, buses were overcrowded and the system financially unstable, charges came in for non-residents, then everyone, and now only students travel free.

## The five functional areas

Learn this table; it is the spine of the course.

| Area | Purpose | Examples from the lecture |
|---|---|---|
| Advanced traffic management systems (ATMS) | manage the network better | variable message signs (VMS), road condition sensors, incident response from the control centre |
| Advanced traveller information systems (ATIS) | make the user better informed so travel decisions improve | GPS, mapping and navigation, journey planning |
| Commercial vehicle operations (CVO) | freight and compliance | weigh in motion for overloaded trucks |
| Advanced public transportation systems (APTS) | better transit operations | online ticketing, bus cards, transit signal priority, connectivity between transit points |
| Advanced vehicle control systems (AVCS) | make the vehicle itself better | ADAS, ABS, braking systems, adaptive cruise control |

AVCS is losing relative importance as automation advances and intelligence migrates into the network.

**Weigh in motion** deserves the detail: trucks overloaded beyond the permitted payload damage infrastructure, and the old enforcement stopped every truck at a scale, causing stop and go delays. Weighing while moving is harder to keep accurate, but the system only needs to be accurate enough that only suspected vehicles are stopped. Units can be mounted on bridges or in the road. **Adaptive cruise control** holds a set speed and adjusts to the vehicle ahead, where simple cruise control only locked the pedal.

## The picture exercise

A city scene with several modes and signals forces the reasoning "what is it, why is it done, why is it intelligent".

- **Red and green lights set into the pavement** at a crossing, for pedestrian safety, because pedestrians ignore the signal. Red is not used everywhere because ultraviolet light makes it insufficiently luminous in daylight. **Tactile tiles** give vibration feedback and double as a teaching tool for children.
- **An exclamation mark on a 60 sign**: the sign talks to vehicles, and the digital map already knows the limit and alerts the driver; older systems used a beacon for point to point communication between sign and vehicle.
- **A police car or ambulance**: emergency vehicles get stuck in the same traffic as everyone else, and connectivity can clear other modes and grant priority, the difference between reaching a hospital and not.
- **Vehicle to vehicle and vehicle to infrastructure alerts**: real time notice of jams, incidents and accidents. Information is only useful if it reaches you before you leave.

## The three cases

**Oyster card, London, 2003.** Transport for London (TfL, transcribed "EFL") introduced an NFC enabled stored value card, topped up at a kiosk or by subscription, with discounted travel. Setup cost almost **300 million**. The overt benefit is easy payment and less cash handling, with its mismanagement and accounting losses, but the real ITS reason is **data**: tap in, tap out, boarding and alighting counts, demand prediction, matching bus size and frequency to the 100 passengers observed at one stop between 8:00 and 8:15. Better level of service raises reliability, which attracts users and lets people give up a car.

**Aalborg, Denmark.** Parking search time was the problem. A parking guidance system publishes availability and shows which car park serves which part of the city, so drivers are guided to a space. The behavioural point is willingness to pay extra for a reserved, reliable space.

**Rome and London access control.** Too many cars entering the centre, so congestion charging at peak hours with enforcement by camera or barrier and penalties for violation. Other cities use emission based access, admitting only the cleanest vehicles. This is the **carrot and stick** approach, developed later.

## Exam signals

The exam is closed book with deliberately brain teasing questions. He states that he will never ask you to define a zebra crossing. He will put a situation in front of you and ask what is intelligent about it, which of the five areas it belongs to, and what data the system needs. Practise with the picture exercise: identify the phenomenon, say why it is done, say why it is intelligent, name the data.
