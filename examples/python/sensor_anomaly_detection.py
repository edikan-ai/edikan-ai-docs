"""
Industrial Sensor Anomaly Detection
Example of detecting anomalies in industrial sensor data using Python
"""

import numpy as np
import pandas as pd
from scipy import signal
from sklearn.ensemble import IsolationForest

def generate_sensor_data(n_samples=1000):
    """Generate synthetic sensor data with anomalies"""
    np.random.seed(42)
    time = np.arange(n_samples)
    
    # Normal operation signal
    normal_signal = 50 + 10 * np.sin(0.1 * time) + np.random.normal(0, 2, n_samples)
    
    # Add anomalies
    anomaly_indices = np.random.choice(n_samples, size=50, replace=False)
    normal_signal[anomaly_indices] += np.random.uniform(-20, 20, size=50)
    
    return pd.DataFrame({
        'timestamp': pd.date_range('2024-01-01', periods=n_samples, freq='T'),
        'temperature': normal_signal
    })

def detect_anomalies(df, contamination=0.05):
    """Detect anomalies using Isolation Forest"""
    # Extract features
    df['rolling_mean'] = df['temperature'].rolling(window=10).mean()
    df['rolling_std'] = df['temperature'].rolling(window=10).std()
    df['diff'] = df['temperature'].diff()
    
    # Prepare features for model
    features = df[['temperature', 'rolling_mean', 'rolling_std', 'diff']].dropna()
    
    # Train Isolation Forest
    clf = IsolationForest(contamination=contamination, random_state=42)
    df.loc[features.index, 'anomaly'] = clf.fit_predict(features)
    df['anomaly'] = df['anomaly'].map({1: 0, -1: 1})  # Convert to 0/1
    
    return df

def main():
    # Generate synthetic sensor data
    sensor_data = generate_sensor_data()
    
    # Detect anomalies
    results = detect_anomalies(sensor_data)
    
    # Display results
    n_anomalies = results['anomaly'].sum()
    print(f"Detected {n_anomalies} anomalies out of {len(results)} readings")
    print(f"Anomaly rate: {100 * n_anomalies / len(results):.2f}%")
    
    # Show sample anomalies
    anomalies = results[results['anomaly'] == 1].head()
    print("\nSample anomalies detected:")
    print(anomalies[['timestamp', 'temperature']])

if __name__ == "__main__":
    main()