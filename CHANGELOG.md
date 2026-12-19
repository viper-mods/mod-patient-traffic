# Changelog

## v0.1.0

- **Patient Traffic Behind You** (mod menu, off until you switch it on): AI cars that queue behind
  your stopped car wait there the way they wait behind another AI car at a red light, a stop sign
  or in a jam, instead of pulling around you or nudging into your bumper. Why the game does it: an
  AI driver blocked by a slow car only waits when that car's own driving AI says it is waiting in
  the junction queue, and the player's car has no driving AI, so to the cars behind you are always
  an obstruction. The mod gives the cars in your lane behind you (up to 30 m back, up to 8 cars)
  the game's own short "brake and hold" order twice a second while you are stopped; their own
  driving task is left alone and they move off about a second after you do. Players' cars and cars
  a mission or another mod owns are never touched.
- **Their Patience** (30 s / 1 min / 2 min / 5 min / No limit, default 1 min): after that long
  stopped, the cars behind may go around after all, so a car left standing in a lane does not
  block the road forever.
- First tried as a Traffic page in Manual Transmission 0.4.23-beta.1; it is its own mod now.
