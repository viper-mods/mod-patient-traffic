# Patient Traffic

AI traffic in GTA VI is patient with other AI cars but not with you: stop at a red light and the
cars behind you pull around you or nudge into your bumper. With this mod they wait in line behind
your stopped car the way they wait behind an AI car, and move off about a second after you do.

A [VIper](https://github.com/viper-community/viper) mod for GTA VI. Install it from the mod store
in the VIper launcher.

## Using it

Open the mod menu (the VIper launcher gives it the next free key from `F5`-`F12`, see **Key
Bindings**; on a controller, hold **View + D-pad Down** and pick **Patient Traffic**) and turn on
**Patient Traffic Behind You**. **Their Patience** (30 s, 1 min, 2 min, 5 min or no limit) is how
long the cars behind wait before they may go around, so a car left standing in a lane does not
block the road forever.

## How it works

An AI driver blocked by a slow car only waits when that car's own driving AI says it is waiting
in the junction queue. The player's car has no driving AI, so to the cars behind it is always an
obstruction they may drive around. While you are stopped in the driver's seat, the mod gives the
cars in your lane behind you (up to 30 m back, up to 8 cars) the game's own short "brake and hold"
order (`TASK_VEHICLE_TEMP_ACTION`, on the vehicle only, so the driver keeps its own drive task),
twice a second. Players' cars and cars a mission or another mod owns are left alone.

## Building

```sh
rustup target add x86_64-pc-windows-msvc
cargo build --release --locked
```

The DLL is `target/x86_64-pc-windows-msvc/release/viper_patient_traffic.dll`.

## Releasing

Bump `version` in `Cargo.toml`, add a `## v<version>` section to `CHANGELOG.md`, and merge to
`main`. GitHub Actions builds and attests the DLL, and the VIper marketplace publishes it.

## License

GPL-3.0-or-later (see `LICENSE`).
