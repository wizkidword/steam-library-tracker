#[derive(Debug, Clone, Eq, PartialEq)]
pub struct AlertFingerprint {
    pub app_id: i64,
    pub store: String,
    pub amount_cents: i64,
}

pub fn should_emit_alert(candidate: &AlertFingerprint, existing: &[AlertFingerprint]) -> bool {
    !existing.iter().any(|alert| {
        alert.app_id == candidate.app_id
            && alert.store.eq_ignore_ascii_case(&candidate.store)
            && alert.amount_cents == candidate.amount_cents
    })
}
