pub const MAX_TELEMETRY_POINTS: usize = 60;

#[derive(Clone)]
pub struct Telemetry {
    pub timestamp: String,
    pub value: f32,
}
