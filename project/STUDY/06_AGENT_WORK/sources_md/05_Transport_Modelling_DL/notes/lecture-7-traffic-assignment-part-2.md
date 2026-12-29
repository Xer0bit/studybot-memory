# Lecture 7: traffic assignment – part 2

Source: knowledge/courses/transport-modelling-dl/text/Transport_Modelling__6_Traffic_Assignment_part_2.pptx.txt

> Starting point is finding shortest path between origin and destination. All assignment types depend on it.

## Summary
Continues directly from Lecture 6 (traffic assignment – part 1). Restates the 4-step model and the two named assignment types (All-or-Nothing, User equilibrium), then focuses this part specifically on how the shortest path between an origin and destination is actually determined: it first shows that a naive greedy, step-by-step nearest-link approach can give the WRONG answer, then introduces Dijkstra's algorithm as the correct solution, states its procedure, and works through an example of finding the shortest path from node A to node H on an 8-node graph.

## Key ideas
- The 4-step model is restated exactly as in part 1: Step 1 Generation (production & attraction), Step 2 Trip distribution, Step 3 Transport mode choice (modal split), Step 4 Traffic assignment.
- An example is referenced again: "Transport model Flanders" (title only; no further detail captured in the extracted text).
- The two types of traffic assignment named for this part (same as part 1) are All-or-Nothing and User equilibrium; the slide text repeats that "all assignment types" depend on first finding the shortest path between origin and destination, and that the next question is "how do we determine the shortest path?"
- The same small example graph from part 1 reappears here: nodes A–F with edge-cost values 3, 2, 3, 5, 3, 2, used to pose the shortest-path problem (A to F).
- A step-by-step "solution" is proposed for finding the shortest path: "Starting from the start node find the shortest link to another node. From that node repeat the previous step several times until you reach the end node." This greedy procedure is applied to find the shortest path from A to F.
- Applying that greedy procedure is explicitly shown to be WRONG on one slide (labelled "WRONG !") and then shown again with a result labelled "Correct" on the next slide — i.e., the naive "always take the shortest next link" rule does not reliably produce the true shortest path, and the slides use this to motivate a proper algorithm.
- Dijkstra's algorithm is introduced as "the most famous algorithm" for the single-source shortest path problem, developed in 1956 by Edsger W. Dijkstra (11 May 1930 – 6 August 2002); Google Maps is cited as an example application.
- The Dijkstra algorithm procedure is given in the text as a sequence of steps (paraphrased order preserved from the slides):
  1. Mark all nodes as unvisited; create a set of all unvisited nodes (the "unvisited set").
  2. Assign every node a tentative distance: zero for the initial node, infinity for all other nodes; set the initial node as "current".
  3. For the current node, consider all of its unvisited neighbours and calculate their tentative distances through the current node.
  4. Compare the newly calculated tentative distance to the node's current assigned value and keep the smaller one.
  5. Once all unvisited neighbours of the current node have been considered, mark the current node as visited and remove it from the unvisited set; a visited node is never checked again.
  6. If the destination node has been marked visited, stop — the algorithm has finished. Otherwise, select the unvisited node with the smallest tentative distance, set it as the new current node, and return to step 3.
- A worked example then applies this procedure to an 8-node graph (nodes A, B, C, D, E, F, G, H) to "determine the shortest path from A to H." The example is shown across several slides as a repeated/iterating table of node labels, tentative-distance values (including ∞ for unvisited nodes), and edge-weight numbers (2, 8, 5, 13, 2, 2, 5, 6, 2, 3, 1, 3, 6, 1), consistent with the algorithm being applied one iteration at a time until node H is reached.

## Definitions
- **Dijkstra's algorithm:** the named single-source shortest-path algorithm, developed in 1956 by Edsger W. Dijkstra; proceeds by maintaining tentative distances from a start node, repeatedly visiting the unvisited node with the smallest tentative distance, and updating its unvisited neighbours' tentative distances, until the destination node is marked visited.
- **Tentative distance:** the working best-known distance from the start node to a given node during the algorithm; initialised to zero for the start node and infinity for all other nodes, then updated downward as shorter paths through visited nodes are found.
- **Unvisited set:** the set of all nodes not yet finalised ("visited") by the algorithm; a node is removed from this set once all of its neighbours have been considered.
- **Current node:** the node currently being processed by the algorithm — initially the start node, thereafter the unvisited node with the smallest tentative distance.

## Formulas and rules
- Dijkstra's algorithm rule for updating a neighbour's tentative distance: compare the newly calculated tentative distance (via the current node) to the neighbour's existing tentative distance, and assign the smaller of the two.
- Dijkstra's algorithm stopping rule: stop once the destination node is marked visited; otherwise continue selecting the unvisited node with the smallest tentative distance as the new current node.
- Example graph (A–F) edge-cost values reused from part 1: 3, 2, 3, 5, 3, 2 (exact node-to-node mapping of these values is diagram-only — see Gaps).

## Gaps
- The exact mapping of edge-cost values to specific node pairs in the A–F graph (slides 5–8) is diagram-only; the text extraction preserves only the set of numbers (3, 2, 3, 5, 3, 2) and node letters, not which edge connects which two nodes.
- Why the naive greedy "shortest next link" approach gives a WRONG result on slide 7 versus a Correct result on slide 8 is shown only via diagram/graphic; the text does not explain in words what differs between the two attempts.
- The worked Dijkstra example (slides 12–19, graph with nodes A–H) is repeated across many slides as flattened tables of node letters, "A"/"C"/"D"/etc. predecessor labels, tentative-distance numbers, and edge weights; the exact graph structure (which edge weight belongs to which pair of nodes) and the final shortest path/distance from A to H are not recoverable from the extracted text — these are diagram/animation-only content.
- Slide 20 repeats "Determine the shortest path from A to H" with only the number "2" captured; it is unclear from the text whether this is the final answer, a slide/step counter, or something else.
- "User equilibrium" is named on slide 5 as one of the two types of traffic assignment covered in this part, but the extracted text of this lecture develops only shortest-path-finding (Dijkstra); no User equilibrium content is present in this file — it is presumably covered elsewhere (part 1 covers related equilibrium concepts via Wardrop's 1st principle).
- The "Transport model Flanders" example (slides 3–4) has no content beyond its title in the extracted text.

## Connects to
- [[lecture-6-traffic-assignment-part-1]] — this lecture continues directly from part 1, which introduced the 4-step model's Step 4, All-or-Nothing assignment, Wardrop's 1st principle, and Incremental Assignment; part 2 fills in how the underlying shortest-path step is actually computed (Dijkstra's algorithm).
- [[chapter-10-traffic-assignment]] — fuller treatment of equilibrium assignment and route choice.
- [[lecture-5-transport-mode-choice]] — Step 3 (mode choice) preceding Step 4 (traffic assignment) in the 4-step model.

## Review
- Explain why finding the shortest path is a prerequisite for both All-or-Nothing and User equilibrium assignment.
- Describe the naive greedy approach to finding a shortest path shown on slides 6–8, and why the slides label its result "WRONG."
- List, in order, the six steps of Dijkstra's algorithm as given in the lecture text.
- Who developed Dijkstra's algorithm and in what year? What type of shortest-path problem does it solve?
- Walk through at least the first two iterations of applying Dijkstra's algorithm to the A-to-H example, using the tentative-distance update rule.
