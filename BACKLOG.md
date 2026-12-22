# Backlog

- [x] Fix attraction logic
- [x] Wire hunger into attraction: `patron_attraction_system` currently ignores `Patron.hunger`; spec requires hunger to exceed a threshold before a patron seeks a register
- [x] The patrons should not line up perfectly when queueing. There should be small variance in their vertical and horizontal positions.
- [x] Create a food entity that implements food of a given craving. Use placeholder graphics to represent each of the food types. Every food type takes up 32x32 pixels
- [x] Create a food spawner. One food item is created every 6 seconds. If a food item already exists on the food spawer, another one may not be created. The food spawner is 48x48 and contains at most a single food item.
- [x] When a patron is first in line at the register, they can put in a request for a food item
- [x] When a patron makes the order, they leave the ordering queue and join a waiting queue.
- [x] Taking the order should not be instant, it should take between 3 seconds and 8 seconds.
- [ ] When a food item is available, the worker should pick it up and hand it to the patron. The food item remains visible and travels along with the worker until it is given to the patron
- [ ] After a worker gives the patron the food item, they walk off screen. The worker and food item are despawned.
- [x] Implement a money system. A money counter is displayed in the top left. It starts at zero. Every time a worker makes an order, the money counter goes up by 10. In the future, food items will cost different amounts of money.
- [ ] There should be speech bubbles in addition to thought bubbles. Speech bubbles are used to model conversation between patrons and workers. There are many use cases for this, but here is the first: When a patron is making an order, the speech bubble contains an icon related to the craving and a question mark emoji. The worker responds by displaying a speech bubble with the craving and the OK emoji.
- [ ] Thought bubbles should appear roughly half as frequently as they do now