use crate::state::AppState;
use std::time::Duration;

const SAMPLE_INTERVAL: Duration = Duration::from_secs(1);

pub fn run(state: AppState) {
    let mut sampler = system_stats::Sampler::new();
    loop {
        let config = state.config.lock().unwrap().system.clone();
        let data = sampler.sample(&config);
        {
            let mut status = state.status.lock().unwrap();
            status.system.enabled = true;
            status.system.simulated = state.simulate;
            status.system.update(data);
        }
        std::thread::sleep(SAMPLE_INTERVAL);
    }
}
