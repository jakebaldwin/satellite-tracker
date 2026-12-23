### Earlier
- created the project and just wrote a rust script that would ping CelesTrak
- wrote a docker-compose to create a postgres database
- wrote initial migrations to store cache

### Sun Nov 29
- Wrote the method to fetch the CelesTrak data for given NORAD ID, or grab from
    cache
- Tested in main with the ISS
- Timescale database will store the rows constantly

### Tue Dec 1
- Refactored single fetch method to make is_fresh a unit

### Fri Dec 4
- Add unit test to is_fresh

### Wed Dec 16
- Made lib.rs and elements.rs to hold fetch/db caching methods, cleared out main
- Created parse_single to isolate parsing of json to Vec<Elements>

### Fri Dec 18
- Stubbed out propagation.rs and the method to determine orbital position given
a time and element

### Sat Dec 19
- Cleaned up propagation.rs, wrote unit tests
- Stubbed out frames.rs to convert from TEME ECI to ECEF. 

### Sun Dec 20 & Mon Dec 21
- Started implementing frames.rs to convert TEME ECI to ECEF. 
- Realized that spg4 approximations are only good up to 1km of error. The way
to correct that is to pull more data from celestrak regarding the earths 
orientation. For now, we add optional parameters to give us the higher accuracy 
once we pass the eop parameters. Caller will be updated later
- added nalgebra so I don't have to rewrite linear algebra libraries
- defined structs for ECEF and TEME ECI so we can enforce proper vectors types 
are being passed

### Tue Dec 22
- Created integration test iss_pipeline.rs
- Converted main.rs into a server with axum, created health endpoint and
get trajectory endpoint. I made it generic for norad_ids so we can expand
to more easier down the line.

### Wed Dec 23
- Created the frontend visualization tool. Hooked it up to the rust server.
- Created Earth.
- Hooked up to trajectory backend, swapped it to return TEME instead of ECEF,
since ECEF cannot be used for accurate rendering
- Got the ISS current position + future position in orbit rendered

### Next Up
- Get earth rendering land more realistically so we can see where the ISS is over
- Consider how this will scale up
- Use a logger instead of println
- Create pods for ingest service, visualizer front end service, backend service


