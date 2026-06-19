pub struct OtelGuard {
    pub tracer_provider: SdkTracerProvider,
    pub meter_provider: SdkMeterProvider,
}

impl Drop for OtelGuard {
    fn drop(&mut self) {
        if let Err(err) = self.tracer_provider.shutdown() {
            eprintln!("OTel TracerProvider shutdown 실패: {err}");
        }
        if let Err(err) = self.meter_provider.shutdown() {
            eprintln!("OTel MeterProvider shutdown 실패: {err}");
        }
    }
}
