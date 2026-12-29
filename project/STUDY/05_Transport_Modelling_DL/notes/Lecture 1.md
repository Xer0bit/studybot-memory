# The Four Step Model: Structure and Input Data

**Course:** Transport Modelling_DL, 2026-2027
**Source:** recorded lecture, `05 - Lecture 1` (12,412 words), with the course introduction video
**Use:** exam only, 100 per cent of the mark, closed book, online, pass at 10/20, non-programmable calculator allowed. This lecture supplies the frame every numerical question sits inside.

## The four stages

The model is called the **four step model**, the **four stage model**, the **traditional transport model** and the **trip based model**. Four names, one thing.

| Stage | Name | Output |
|---|---|---|
| 1 | Trip generation (production plus attraction) | trips produced by and attracted to each zone |
| 2 | Trip distribution | the OD matrix, `Tij` |
| 3 | Modal split, also transport mode choice | one OD matrix per mode |
| 4 | Traffic assignment, also trip assignment | volume per link, in vehicles per hour |

Stages 1 to 3 are **demand** stages and work only with zones. Stage 4 is the **supply** stage, the first that needs the network. A question asking why trip generation ignores the network is answered exactly this way.

The rival approach is **activity based modelling**: the trip is derived demand from taking part in an activity, you attend a class and therefore travel from home to the university. It is more advanced and used by consultants and in most developed countries, but this course follows the traditional model because most practice still runs on it.

Why model at all: a new link is proposed and nobody knows how many lanes it needs; run the four stages and assignment returns vehicles per hour on the hypothetical link, which is the basis for deciding whether to build it. Note the aggregation: individuals, grouped into zones, ending in vehicles per hour.

## Input data

Three blocks: **zones**, the **network**, then **base year data** and **future planning data**. Base year data is collected where the model is calibrated; future planning data is fed into the calibrated model to infer the future. The stages chain, generation output being distribution input and so on.

### Zones

Zones exist because the approach is **aggregated**: it models collective units, not persons or households, so the unit must be bigger than a household, that is several households. Hence the alternative name **zonal based modelling**.

- Traffic analysis zone (TAZ) and zone are the same thing. Flemish hierarchy: municipalities are **zones**, areas inside a municipality are **subzones** (the Hasselt map), and further subdivision gives **building blocks**. One American system uses a single building as a zone, which needs very detailed data.
- Size: no fixed rule, but a zone usually holds a population of a few hundred, 100, 200 or 300 depending on study area size. Aim at zones of roughly equal population, so centre zones are small and outer zones large.
- Homogeneity: a zone should be homogeneous in one aspect, such as population density, number of jobs, or degree of urbanisation (an industrial estate can be one zone). Without such data, fall back on **administrative boundaries**, which already exist.
- Zoning depends on study area (states for a national US model, cities for a state model, subdivisions for a city model) and on objective: parking demand in the centre needs a fine central subdivision, how much traffic Hasselt puts on a passing motorway does not.

Data per zone: population, number of jobs, land use, degree of urbanisation.

### Networks

A network is **nodes plus links**. On roads, intersections are nodes (signalised junction, roundabout and give way are different node types) and the road between two nodes is a link. For public transport, bus stops are nodes and routes are links. Bicycle has its own network because cyclists often cannot use the car alignment. Each mode needs its own network because you cannot build a bicycle route, or a two bus public transport route, on a car network. Only the **car network** is used in this course.

Link attributes: **speed** (the lecture uses 50, 70, 90 and 120), **length**, **capacity** (a function of the number of lanes, one or two lanes, one way or two way). These are downloadable from OpenStreetMap, and authorities sometimes supply **level of service (LOS)** data, meaning travel times and travel costs.

### Connecting zones to the network

The two layers must be joined. Each zone gets a **centroid** holding all its produced and attracted trips, connected to one or more network nodes by **dummy links**. Dummy links do not exist in reality, they are a modelling device. Use several per centroid, otherwise one link, then one road link, carries the whole zone's traffic at an unrealistic volume.

## Stage 1 in outline

- **Production**: trips generated in a zone as a function of personal and environmental characteristics; independent of destination.
- **Attraction**: trips attracted by a zone as a function of employment, land use and accessibility; independent of origin.
- **Balancing**: total departures must equal total arrivals, `sum(Oi) = sum(Dj)`. Unbalanced input destroys stage 2. The factor is `alpha = sum(Oi) / sum(Dj)`, applied to every attraction, because production estimates are held to be more reliable.

## Stage 2 in outline

Output is the OD matrix, rows origins, columns destinations, `tij` for base year and `Tij` for forecast. Row sums are `Oi`, column sums `Dj`. The lecture's five zone example: production column 50, 90, 30, 120, 100 with total `T = 390`; attraction row 20, 0, 280, ...; cell a to a is 0, so no intra-zonal trips; all 50 trips from a go to c. The same numbers can be drawn as a **desire line diagram**, where line thickness is the strength of interaction, that is the number of trips.

## Stage 3 in outline

Distribution gives trips per OD pair regardless of mode; modal split assigns a mode. Of the 50 trips from a to c, how many by car, public transport, bicycle. Taxonomy: car (driver or passenger), public transport (park and ride, walk access or kiss and ride access), non-motorised (bicycle, walk), plus car sharing, ride sharing, taxi and, in developing countries, motorcycles. Choice depends on mode characteristics, trip purpose and personal characteristics (age, gender, licence, household car ownership). One OD matrix per mode, and the all-mode matrix is their sum.

## Stage 4 in outline

Assignment, also the **route choice model**, spreads the car OD matrix over the available routes and reports volume per link. The standard output is the **V/C ratio**, volume over capacity:

- V/C = 0.5: fewer vehicles than capacity, condition fine.
- V/C = 1.0: vehicles equal capacity, severe condition.
- V/C = 1.2, 1.3, 1.4: demand above capacity, jam.

V/C suits cars because volume and capacity are both vehicles. Public transport needs capacity against passengers boarding, and bicycle capacity is still a research question.

## The iteration and consistency argument

Assignment produces link flows, link flows imply travel times, travel times feed back into modal split. If modal split chose car because car gave 10 minutes against public transport's 20, and assignment then loads the car route with a much longer time, the model is inconsistent. So iterate: assignment, back to modal split, assign again, until travel times agree across distribution, modal split and assignment. The loop usually sits inside assignment, but models now iterate modal split and distribution too; trip generation is still treated independently. The software that does this, TransCAD (Canada), Visum (German), Omnitrans (possibly Dutch) and EMME/2, 3 and 4, runs the same four stages, so the theory is the transferable part.

## Typical exam question shapes

1. Name the four stages, say which are demand and which is supply, and what each outputs.
2. Why are zones needed, and what size should they be? Answer in terms of aggregation and equal population.
3. Explain the centroid and dummy link, and why several dummy links are used.
4. Explain why the stages must be iterated, using the 10 minute car against 20 minute public transport case.

## Where students lose marks

- Writing "model split". The transcript does, the exam will not.
- Saying assignment chooses modes. Routes are chosen; modes were fixed in stage 3.
- Forgetting that stage 1 output must be balanced before stage 2, or applying alpha to productions instead of attractions.
- Giving a fixed zone size, or omitting the iteration argument, which is the only conceptual part of the lecture.
