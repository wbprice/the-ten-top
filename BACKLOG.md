# Backlog

- [x] Fix attraction logic
- [x] Wire hunger into attraction: `patron_attraction_system` currently ignores `Patron.hunger`; spec requires hunger to exceed a threshold before a patron seeks a register
- [x] The patrons should not line up perfectly when queueing. There should be small variance in their vertical and horizontal positions.
- [x] Create a food entity that implements food of a given craving. Use placeholder graphics to represent each of the food types. Every food type takes up 32x32 pixels
- [x] Create a food spawner. One food item is created every 6 seconds. If a food item already exists on the food spawer, another one may not be created. The food spawner is 48x48 and contains at most a single food item.
- [x] When a patron is first in line at the register, they can put in a request for a food item
- [ ] When a patron makes the order, they leave the ordering queue and join a waiting queue.
