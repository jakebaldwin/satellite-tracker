# satellite tracker

To run a database migration, do: 
`sqlx migrate run`

To spin up the database, and in the future, the application, run 
`docker-compose down -v && docker-compose up -d`

# punch list
- Let's pull the earths orientation data from CelesTrak as well, and update the
callers to frames.rs to to reduce our error in positioning ecef.
- can convert TEME ECI velocity vector to ECEF if we determine its needed later
- Once I get the ISS orbit pulled, propagated, and visualized, consider adding
the Nancy Grace Roman telescope, its trajectory and orientation, perhaps
even its FOV
