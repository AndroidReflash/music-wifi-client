use player_core::BandsListener;

use crate::notify::NoticeTx;

pub(super) struct BandsListenerSink {
    pub(super) sender: NoticeTx<Vec<f64>>,
}

impl BandsListener for BandsListenerSink {
    fn on_bands(&self, bands: Vec<f64>) {
        let _ = self.sender.send(bands);
    }
}
