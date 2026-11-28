# Container-Loading

# Problems

- Collision
  - Use locks on nodes to prevent collisions
  - Collisions can occur between carriers parallel tracks
- Waiting zone
  - A carrier may visit a waiting zone so that the crane can pick up the container, but another carrier maybe be inside the zone while visiting
- Ships
  - A carrier that is picking up a further container for ship x maybe arrive after a carrier is placing a container for ship x+1 already

# TODO
1. Fix shipment issue ordering, around time 600 for normal_basic_01 - DONE?
   1.2. New Problem: All should be ordered
2. Fix node locking 
3. Fix carrier inside dispatch zone
4. Fix parallel tracks collision (Hardest)
5. Fix solve speed, slow for large/normal instances
6. Add extra nodes in between storage unit sections