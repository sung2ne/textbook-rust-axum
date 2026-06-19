use crate::middleware::rate_limit_error::rate_limit_error_response;

let governor_conf = GovernorConfigBuilder::default()
    .per_second(10)
    .burst_size(30)
    .key_extractor(ForwardedIpKeyExtractor)
    .error_handler(move |e| rate_limit_error_response(e))
    .finish()
    .unwrap();
