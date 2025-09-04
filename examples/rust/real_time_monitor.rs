// Real-time Industrial Process Monitor in Rust
// High-performance monitoring with memory safety

use std::collections::VecDeque;
use std::time::{Duration, Instant};
use std::thread;

#[derive(Debug, Clone)]
struct SensorReading {
    timestamp: Instant,
    temperature: f64,
    pressure: f64,
    flow_rate: f64,
}

struct ProcessMonitor {
    buffer: VecDeque<SensorReading>,
    buffer_size: usize,
    alert_thresholds: AlertThresholds,
}

#[derive(Debug)]
struct AlertThresholds {
    temp_max: f64,
    temp_min: f64,
    pressure_max: f64,
    flow_rate_min: f64,
}

impl ProcessMonitor {
    fn new(buffer_size: usize) -> Self {
        ProcessMonitor {
            buffer: VecDeque::with_capacity(buffer_size),
            buffer_size,
            alert_thresholds: AlertThresholds {
                temp_max: 85.0,
                temp_min: 20.0,
                pressure_max: 150.0,
                flow_rate_min: 10.0,
            },
        }
    }

    fn add_reading(&mut self, reading: SensorReading) {
        if self.buffer.len() >= self.buffer_size {
            self.buffer.pop_front();
        }
        self.buffer.push_back(reading);
        self.check_alerts(&reading);
    }

    fn check_alerts(&self, reading: &SensorReading) {
        if reading.temperature > self.alert_thresholds.temp_max {
            println!("⚠️  ALERT: Temperature too high: {:.2}°C", reading.temperature);
        }
        if reading.temperature < self.alert_thresholds.temp_min {
            println!("⚠️  ALERT: Temperature too low: {:.2}°C", reading.temperature);
        }
        if reading.pressure > self.alert_thresholds.pressure_max {
            println!("⚠️  ALERT: Pressure exceeds limit: {:.2} bar", reading.pressure);
        }
        if reading.flow_rate < self.alert_thresholds.flow_rate_min {
            println!("⚠️  ALERT: Flow rate too low: {:.2} L/min", reading.flow_rate);
        }
    }

    fn get_statistics(&self) -> Statistics {
        let temps: Vec<f64> = self.buffer.iter().map(|r| r.temperature).collect();
        let pressures: Vec<f64> = self.buffer.iter().map(|r| r.pressure).collect();
        let flows: Vec<f64> = self.buffer.iter().map(|r| r.flow_rate).collect();

        Statistics {
            avg_temperature: average(&temps),
            avg_pressure: average(&pressures),
            avg_flow_rate: average(&flows),
            std_temperature: std_deviation(&temps),
        }
    }
}

#[derive(Debug)]
struct Statistics {
    avg_temperature: f64,
    avg_pressure: f64,
    avg_flow_rate: f64,
    std_temperature: f64,
}

fn average(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.iter().sum::<f64>() / values.len() as f64
}

fn std_deviation(values: &[f64]) -> f64 {
    if values.len() <= 1 {
        return 0.0;
    }
    let avg = average(values);
    let variance = values.iter()
        .map(|v| (v - avg).powi(2))
        .sum::<f64>() / values.len() as f64;
    variance.sqrt()
}

fn simulate_sensor_reading() -> SensorReading {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    
    SensorReading {
        timestamp: Instant::now(),
        temperature: 50.0 + rng.gen_range(-10.0..10.0),
        pressure: 100.0 + rng.gen_range(-20.0..20.0),
        flow_rate: 50.0 + rng.gen_range(-15.0..15.0),
    }
}

fn main() {
    println!("🏭 Industrial Process Monitor Starting...");
    
    let mut monitor = ProcessMonitor::new(100);
    
    // Simulate real-time monitoring
    for i in 1..=20 {
        let reading = simulate_sensor_reading();
        
        println!("\n📊 Reading #{}", i);
        println!("  Temperature: {:.2}°C", reading.temperature);
        println!("  Pressure: {:.2} bar", reading.pressure);
        println!("  Flow Rate: {:.2} L/min", reading.flow_rate);
        
        monitor.add_reading(reading);
        
        if i % 5 == 0 {
            let stats = monitor.get_statistics();
            println!("\n📈 Statistics (last {} readings):", monitor.buffer.len());
            println!("  Avg Temperature: {:.2}°C (σ={:.2})", 
                     stats.avg_temperature, stats.std_temperature);
            println!("  Avg Pressure: {:.2} bar", stats.avg_pressure);
            println!("  Avg Flow Rate: {:.2} L/min", stats.avg_flow_rate);
        }
        
        thread::sleep(Duration::from_millis(500));
    }
    
    println!("\n✅ Monitoring session complete");
}