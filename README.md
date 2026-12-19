# Satellite Tracker

To run a database migration, do: 
`sqlx migrate run`

To spin up the database, and in the future, the application, run 
`docker-compose down -v && docker-compose up -d`

Once I get the ISS orbit pulled, propagated, and visualized, consider adding
the Nancy Grace Roman telescope, its trajectory and orientation, perhaps
even its FOV
