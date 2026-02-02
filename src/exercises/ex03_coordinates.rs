//! Exercise 03: Coordinate Transforms
//!
//! Convert between Cartesian (x, y, z) and spherical (latitude, longitude, altitude)
//! coordinates - essential for landing site calculations and ground communication.
//!
//! # Your Mission
//!
//! Implement functions to convert between coordinate systems.
//!
//! # AGC Context
//!
//! From LATITUDE_LONGITUDE_SUBROUTINES.agc:
//! The AGC needed to convert between:
//! - Moon-centered Cartesian coordinates (for orbital calculations)
//! - Latitude/longitude (for landing site and communication)
//! - Local vertical frame (for descent guidance)

use std::f64::consts::PI;
use super::ex01_vectors::Vector3D;

/// Spherical coordinates: latitude, longitude, and radius/altitude.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SphericalCoord {
    /// Latitude in radians (-π/2 to π/2, positive north)
    pub latitude: f64,
    /// Longitude in radians (-π to π, positive east)
    pub longitude: f64,
    /// Distance from center (radius) or height above surface (altitude)
    pub radius: f64,
}

/// Geographic coordinates on a celestial body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoCoord {
    /// Latitude in degrees (-90 to 90)
    pub lat_deg: f64,
    /// Longitude in degrees (-180 to 180)
    pub lon_deg: f64,
    /// Altitude above surface in km
    pub altitude_km: f64,
}

impl SphericalCoord {
    /// Create new spherical coordinates.
    pub fn new(latitude: f64, longitude: f64, radius: f64) -> Self {
        SphericalCoord { latitude, longitude, radius }
    }
}

impl GeoCoord {
    /// Create new geographic coordinates.
    pub fn new(lat_deg: f64, lon_deg: f64, altitude_km: f64) -> Self {
        GeoCoord { lat_deg, lon_deg, altitude_km }
    }

    /// Convert to radians-based spherical coordinates.
    ///
    /// # Arguments
    /// * `body_radius` - Radius of the celestial body in km
    pub fn to_spherical(&self, body_radius: f64) -> SphericalCoord {
        SphericalCoord {
            latitude: self.lat_deg.to_radians(),
            longitude: self.lon_deg.to_radians(),
            radius: body_radius + self.altitude_km,
        }
    }
}

/// Convert Cartesian coordinates to spherical (lat, lon, radius).
///
/// # AGC Usage
/// Used to determine spacecraft position relative to landing site.
///
/// # Arguments
/// * `position` - Position vector in body-centered Cartesian coordinates
///
/// # Returns
/// * `Some(SphericalCoord)` - The spherical coordinates
/// * `None` - If the position is at the origin (undefined lat/lon)
///
/// # Example
/// ```
/// use apollo_rust_exercises::exercises::ex03_coordinates::*;
/// use apollo_rust_exercises::Vector3D;
///
/// // Point on the positive X axis
/// let pos = Vector3D::new(1737.4, 0.0, 0.0);
/// let spherical = cartesian_to_spherical(&pos).unwrap();
/// assert!((spherical.latitude - 0.0).abs() < 1e-10);
/// assert!((spherical.longitude - 0.0).abs() < 1e-10);
/// ```
pub fn cartesian_to_spherical(position: &Vector3D) -> Option<SphericalCoord> {
    // TODO: Implement conversion from Cartesian to spherical coordinates
    //
    // Formulas:
    //   radius = sqrt(x² + y² + z²)
    //   latitude = asin(z / radius)       -- or atan2(z, sqrt(x² + y²))
    //   longitude = atan2(y, x)
    //
    // Return None if radius is (nearly) zero
    todo!("Implement cartesian_to_spherical")
}

/// Convert spherical coordinates to Cartesian.
///
/// # AGC Usage
/// Used to compute position vectors from known landing coordinates.
///
/// # Example
/// ```
/// use apollo_rust_exercises::exercises::ex03_coordinates::*;
/// use std::f64::consts::PI;
///
/// // North pole of the Moon
/// let spherical = SphericalCoord::new(PI/2.0, 0.0, 1737.4);
/// let cartesian = spherical_to_cartesian(&spherical);
/// assert!((cartesian.z - 1737.4).abs() < 1e-6);
/// ```
pub fn spherical_to_cartesian(coords: &SphericalCoord) -> Vector3D {
    // TODO: Implement conversion from spherical to Cartesian coordinates
    //
    // Formulas:
    //   x = radius * cos(latitude) * cos(longitude)
    //   y = radius * cos(latitude) * sin(longitude)
    //   z = radius * sin(latitude)
    todo!("Implement spherical_to_cartesian")
}

/// Calculate the great-circle distance between two points on a sphere.
///
/// Uses the haversine formula for numerical stability.
///
/// # Arguments
/// * `coord1` - First point (spherical coordinates)
/// * `coord2` - Second point (spherical coordinates)
///
/// # Returns
/// Distance along the surface (arc length) in the same units as radius
///
/// # AGC Usage
/// Used to calculate distance to landing site for descent guidance.
pub fn great_circle_distance(coord1: &SphericalCoord, coord2: &SphericalCoord) -> f64 {
    // TODO: Implement great-circle distance calculation
    //
    // Haversine formula:
    //   a = sin²(Δlat/2) + cos(lat1) * cos(lat2) * sin²(Δlon/2)
    //   c = 2 * atan2(sqrt(a), sqrt(1-a))
    //   distance = radius * c
    //
    // Use the average radius of the two points
    todo!("Implement great_circle_distance")
}

/// Calculate the bearing (direction) from one point to another.
///
/// # Arguments
/// * `from` - Starting point
/// * `to` - Destination point
///
/// # Returns
/// Bearing in radians (0 = north, π/2 = east)
pub fn bearing(from: &SphericalCoord, to: &SphericalCoord) -> f64 {
    // TODO: Implement bearing calculation
    //
    // Formula:
    //   y = sin(Δlon) * cos(lat2)
    //   x = cos(lat1) * sin(lat2) - sin(lat1) * cos(lat2) * cos(Δlon)
    //   bearing = atan2(y, x)
    todo!("Implement bearing")
}

/// Normalize longitude to the range [-π, π).
pub fn normalize_longitude(lon: f64) -> f64 {
    // TODO: Implement longitude normalization
    // The result should be in [-π, π)
    todo!("Implement normalize_longitude")
}

/// Normalize latitude to valid range and adjust longitude if needed.
///
/// Latitude must be in [-π/2, π/2]. If latitude exceeds π/2 (e.g., going
/// over the pole), adjust both latitude and longitude appropriately.
pub fn normalize_latitude(lat: f64, lon: f64) -> (f64, f64) {
    // TODO: Implement latitude normalization
    // This is tricky - if lat > π/2, the point has "gone over the pole"
    // and longitude should flip by π
    todo!("Implement normalize_latitude")
}

// Solutions (only compiled with --features solutions)
#[cfg(feature = "solutions")]
pub mod solutions {
    use super::*;

    pub fn cartesian_to_spherical_solution(position: &Vector3D) -> Option<SphericalCoord> {
        let radius = position.magnitude();
        if radius < 1e-12 {
            return None;
        }

        let latitude = (position.z / radius).asin();
        let longitude = position.y.atan2(position.x);

        Some(SphericalCoord::new(latitude, longitude, radius))
    }

    pub fn spherical_to_cartesian_solution(coords: &SphericalCoord) -> Vector3D {
        let cos_lat = coords.latitude.cos();
        Vector3D::new(
            coords.radius * cos_lat * coords.longitude.cos(),
            coords.radius * cos_lat * coords.longitude.sin(),
            coords.radius * coords.latitude.sin(),
        )
    }

    pub fn great_circle_distance_solution(coord1: &SphericalCoord, coord2: &SphericalCoord) -> f64 {
        let lat1 = coord1.latitude;
        let lat2 = coord2.latitude;
        let delta_lat = lat2 - lat1;
        let delta_lon = coord2.longitude - coord1.longitude;

        let a = (delta_lat / 2.0).sin().powi(2)
            + lat1.cos() * lat2.cos() * (delta_lon / 2.0).sin().powi(2);
        let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

        let avg_radius = (coord1.radius + coord2.radius) / 2.0;
        avg_radius * c
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::helpers::MOON_RADIUS;

    const EPSILON: f64 = 1e-9;

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < EPSILON
    }

    #[test]
    fn test_cartesian_to_spherical_equator() {
        // Point on equator, prime meridian
        let pos = Vector3D::new(MOON_RADIUS, 0.0, 0.0);
        let spherical = cartesian_to_spherical(&pos).unwrap();

        assert!(approx_eq(spherical.latitude, 0.0));
        assert!(approx_eq(spherical.longitude, 0.0));
        assert!(approx_eq(spherical.radius, MOON_RADIUS));
    }

    #[test]
    fn test_cartesian_to_spherical_north_pole() {
        let pos = Vector3D::new(0.0, 0.0, MOON_RADIUS);
        let spherical = cartesian_to_spherical(&pos).unwrap();

        assert!(approx_eq(spherical.latitude, PI / 2.0));
        assert!(approx_eq(spherical.radius, MOON_RADIUS));
    }

    #[test]
    fn test_cartesian_to_spherical_origin() {
        let pos = Vector3D::zero();
        assert!(cartesian_to_spherical(&pos).is_none());
    }

    #[test]
    fn test_spherical_to_cartesian_equator() {
        let spherical = SphericalCoord::new(0.0, 0.0, MOON_RADIUS);
        let cartesian = spherical_to_cartesian(&spherical);

        assert!(approx_eq(cartesian.x, MOON_RADIUS));
        assert!(approx_eq(cartesian.y, 0.0));
        assert!(approx_eq(cartesian.z, 0.0));
    }

    #[test]
    fn test_spherical_to_cartesian_90_east() {
        let spherical = SphericalCoord::new(0.0, PI / 2.0, MOON_RADIUS);
        let cartesian = spherical_to_cartesian(&spherical);

        assert!(approx_eq(cartesian.x, 0.0));
        assert!(approx_eq(cartesian.y, MOON_RADIUS));
        assert!(approx_eq(cartesian.z, 0.0));
    }

    #[test]
    fn test_roundtrip_cartesian_spherical() {
        let original = Vector3D::new(1000.0, 500.0, 750.0);
        let spherical = cartesian_to_spherical(&original).unwrap();
        let back = spherical_to_cartesian(&spherical);

        assert!(approx_eq(original.x, back.x));
        assert!(approx_eq(original.y, back.y));
        assert!(approx_eq(original.z, back.z));
    }

    #[test]
    fn test_great_circle_same_point() {
        let coord = SphericalCoord::new(0.0, 0.0, MOON_RADIUS);
        let distance = great_circle_distance(&coord, &coord);
        assert!(approx_eq(distance, 0.0));
    }

    #[test]
    fn test_great_circle_quarter_circle() {
        // From equator/prime meridian to north pole
        let coord1 = SphericalCoord::new(0.0, 0.0, MOON_RADIUS);
        let coord2 = SphericalCoord::new(PI / 2.0, 0.0, MOON_RADIUS);
        let distance = great_circle_distance(&coord1, &coord2);

        // Quarter circumference
        let expected = (PI / 2.0) * MOON_RADIUS;
        assert!((distance - expected).abs() < 1.0); // Within 1 km
    }

    #[test]
    fn test_normalize_longitude() {
        assert!(approx_eq(normalize_longitude(0.0), 0.0));
        assert!(approx_eq(normalize_longitude(PI), PI) || approx_eq(normalize_longitude(PI), -PI));
        assert!(approx_eq(normalize_longitude(3.0 * PI), PI) || approx_eq(normalize_longitude(3.0 * PI), -PI));
        assert!(approx_eq(normalize_longitude(-3.0 * PI), PI) || approx_eq(normalize_longitude(-3.0 * PI), -PI));
    }

    #[test]
    fn test_geo_to_spherical() {
        // Apollo 11 landing site: 0.67408°N, 23.47297°E
        let landing_site = GeoCoord::new(0.67408, 23.47297, 0.0);
        let spherical = landing_site.to_spherical(MOON_RADIUS);

        assert!(approx_eq(spherical.latitude, 0.67408_f64.to_radians()));
        assert!(approx_eq(spherical.longitude, 23.47297_f64.to_radians()));
        assert!(approx_eq(spherical.radius, MOON_RADIUS));
    }
}
