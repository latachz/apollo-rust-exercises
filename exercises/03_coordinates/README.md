# Exercise 03: Coordinate Transforms

The Moon doesn't care about latitude and longitude - it only knows position vectors. But humans need coordinates they can understand, especially when trying to land on a specific spot.

## Your Mission

Implement coordinate conversion functions in `src/exercises/ex03_coordinates.rs`.

## AGC Context

The Apollo 11 landing site was specified as:
- **Latitude:** 0.67408° N
- **Longitude:** 23.47297° E
- **Location:** Sea of Tranquility

The AGC had to convert these human-readable coordinates into position vectors for guidance calculations, then back again for display to the crew.

From LATITUDE_LONGITUDE_SUBROUTINES.agc:
```agc
# SUBROUTINE TO CONVERT POSITION VECTOR TO LAT-LONG
#
# CALLING SEQUENCE:
#     CALL    LATLONG
#
# INPUT:
#     MPAC = POSITION VECTOR (METERS, DOUBLE PRECISION)
#
# OUTPUT:
#     LATITUDE = SINGLE PRECISION REVOLUTIONS
#     LONGITUDE = SINGLE PRECISION REVOLUTIONS
```

## Rust Concepts

### Option<T>
```rust
pub fn cartesian_to_spherical(position: &Vector3D) -> Option<SphericalCoord> {
    if radius < 1e-12 {
        return None;  // Can't compute lat/lon at origin
    }
    Some(SphericalCoord { ... })
}
```

`Option` represents a value that might not exist:
- `Some(value)` - The value exists
- `None` - No value

### Unwrapping Options
```rust
// Panics if None - use sparingly!
let coord = cartesian_to_spherical(&pos).unwrap();

// Better: handle the None case
let coord = match cartesian_to_spherical(&pos) {
    Some(c) => c,
    None => return,  // or handle differently
};

// Or use if-let
if let Some(coord) = cartesian_to_spherical(&pos) {
    // Use coord
}
```

### f64 Math Methods
Rust's `f64` has methods for common math operations:
```rust
let x: f64 = 1.5;
x.sin()          // Sine
x.cos()          // Cosine
x.tan()          // Tangent
x.asin()         // Arc sine
x.atan2(y)       // Arc tangent of x/y, handling quadrants
x.sqrt()         // Square root
x.powi(2)        // Integer power (x²)
x.to_radians()   // Degrees to radians
x.to_degrees()   // Radians to degrees
```

## Mathematical Background

### Cartesian to Spherical
Given position (x, y, z):
- **Radius:** $r = \sqrt{x^2 + y^2 + z^2}$
- **Latitude:** $\phi = \arcsin(z/r)$
- **Longitude:** $\lambda = \arctan2(y, x)$

### Spherical to Cartesian
Given (latitude φ, longitude λ, radius r):
- $x = r \cos\phi \cos\lambda$
- $y = r \cos\phi \sin\lambda$
- $z = r \sin\phi$

### Great Circle Distance (Haversine Formula)
The shortest path on a sphere between two points:

$$a = \sin^2\left(\frac{\Delta\phi}{2}\right) + \cos\phi_1 \cos\phi_2 \sin^2\left(\frac{\Delta\lambda}{2}\right)$$

$$c = 2 \arctan2\left(\sqrt{a}, \sqrt{1-a}\right)$$

$$d = r \cdot c$$

## Running Tests

```bash
cargo test ex03 -- --nocapture
```

## Hints

<details>
<summary>Hint 1: cartesian_to_spherical</summary>

```rust
let radius = position.magnitude();
if radius < 1e-12 {
    return None;
}
let latitude = (position.z / radius).asin();
let longitude = position.y.atan2(position.x);
Some(SphericalCoord::new(latitude, longitude, radius))
```
</details>

<details>
<summary>Hint 2: spherical_to_cartesian</summary>

```rust
let cos_lat = coords.latitude.cos();
Vector3D::new(
    coords.radius * cos_lat * coords.longitude.cos(),
    coords.radius * cos_lat * coords.longitude.sin(),
    coords.radius * coords.latitude.sin(),
)
```
</details>

<details>
<summary>Hint 3: great_circle_distance</summary>

Use the haversine formula. Remember to handle the case where both points are the same (a = 0).

```rust
let a = (delta_lat / 2.0).sin().powi(2)
    + lat1.cos() * lat2.cos() * (delta_lon / 2.0).sin().powi(2);
let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
```
</details>

<details>
<summary>Hint 4: normalize_longitude</summary>

Use modular arithmetic, but be careful with negative values:
```rust
let mut result = lon % (2.0 * PI);
if result > PI {
    result -= 2.0 * PI;
}
if result <= -PI {
    result += 2.0 * PI;
}
```
</details>

## Did You Know?

The Apollo 11 landing site was chosen carefully:
- Near the lunar equator (easier to reach)
- On the near side (for radio communication)
- Relatively flat terrain
- Good lighting conditions in July 1969

Neil Armstrong famously had to fly past the planned landing zone because it was strewn with boulders. He used about 25 seconds of fuel to find a safer spot - one of the most celebrated feats of manual piloting in history.

The coordinates he eventually landed at were only about 6 km from the original target, but those 6 km made the difference between success and disaster.
