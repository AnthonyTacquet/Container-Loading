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
1. Fix carrier inside dispatch zone 
    1.1. Create special bubbles for dispatch zones
2. Fix solve speed, slow for large/normal instances - Has Improved
3. Add extra nodes in between storage unit sections