use ort::{Environment, Session, SessionBuilder, Value};
use ndarray::{Array2, ArrayView2};
use std::sync::Arc;
use tracing::{info, error};

pub struct OnnxInference {
    session: Session,
    input_name: String,
}

impl OnnxInference {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        info!("Initializing ONNX Runtime (CPU-only)...");

        // Create environment with single thread to reduce CPU footprint
        let env = Arc::new(
            Environment::builder()
                .with_name("nexus_inference")
                .with_log_level(ort::LoggingLevel::Warning)
                .build()?
        );

        // Build session optimized for CPU inference
        let session = SessionBuilder::new(&env)?
            .with_optimization_level(ort::GraphOptimizationLevel::Level3)?
            .with_intra_threads(1)?
            .with_model_from_file("models/fow_predictor.onnx")?;

        let input_name = session
            .inputs
            .first()
            .map(|i| i.name.clone())
            .unwrap_or_else(|| "input".to_string());

        info!("ONNX model loaded successfully. Input name: {}", input_name);

        Ok(Self {
            session,
            input_name,
        })
    }

    /// Run inference on game state features and return fog-of-war probabilities (10x10 grid)
    /// Target latency: < 2ms
    pub fn predict(&self, features: &[[f32; 20]]) -> Result<[[f32; 10]; 10], Box<dyn std::error::Error>> {
        let start = std::time::Instant::now();

        // Flatten features into a 2D array [batch=1, features]
        let flat: Vec<f32> = features.iter().flatten().copied().collect();
        let input_array = Array2::from_shape_vec((1, flat.len()), flat)?;

        let input_value = Value::from_array(input_array.view().into_dyn())?;

        let outputs = self.session.run(vec![(self.input_name.clone(), input_value)])?;

        // Extract output tensor and reshape to 10x10
        let output_tensor = outputs
            .first()
            .ok_or("No output from model")?
            .1
            .try_extract::<f32>()?;

        let view = output_tensor.view();
        let shape = view.shape();

        if shape.len() != 3 || shape[0] != 1 || shape[1] != 10 || shape[2] != 10 {
            return Err(format!("Unexpected output shape: {:?}", shape).into());
        }

        let mut result = [[0.0f32; 10]; 10];
        for x in 0..10 {
            for y in 0..10 {
                result[x][y] = view[[0, x, y]];
            }
        }

        let elapsed = start.elapsed();
        if elapsed.as_millis() > 2 {
            tracing::warn!("ONNX inference took {:?} (target < 2ms)", elapsed);
        }

        Ok(result)
    }
}
