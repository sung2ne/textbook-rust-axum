impl Drop for OtelGuard {
    fn drop(&mut self) {
        if let Err(err) = self.tracer_provider.shutdown() {
            eprintln!("OTel TracerProvider shutdown 실패: {err}");
        }
    }
}
