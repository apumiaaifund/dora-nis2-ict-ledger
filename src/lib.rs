#![forbid(unsafe_code)]

/// EU DORA (Reg. 2022/2554 Art. 19) & NIS2 (Art. 23) statutory SLA windows in seconds.
pub const DORA_INITIAL_NOTIFICATION_SECS: u64 = 4 * 3600;
pub const DORA_INTERMEDIATE_REPORT_SECS: u64 = 72 * 3600;
pub const DORA_FINAL_REPORT_SECS: u64 = 30 * 86400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IncidentStage {
    InitialNotification,
    IntermediateReport,
    FinalReport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlaAuditResult {
    pub elapsed_secs: u64,
    pub statutory_limit_secs: u64,
    pub compliant: bool,
    pub overrun_secs: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VendorConcentrationResult {
    pub vendor_spend_cents: i128,
    pub total_ict_spend_cents: i128,
    pub share_bps: i128,
    pub threshold_bps: i128,
    pub breach: bool,
}

/// Evaluates DORA/NIS2 incident reporting timeliness using exact integer seconds.
pub fn audit_incident_sla(stage: IncidentStage, elapsed_secs: u64) -> SlaAuditResult {
    let limit = match stage {
        IncidentStage::InitialNotification => DORA_INITIAL_NOTIFICATION_SECS,
        IncidentStage::IntermediateReport => DORA_INTERMEDIATE_REPORT_SECS,
        IncidentStage::FinalReport => DORA_FINAL_REPORT_SECS,
    };
    let compliant = elapsed_secs <= limit;
    let overrun_secs = elapsed_secs.saturating_sub(limit);
    SlaAuditResult {
        elapsed_secs,
        statutory_limit_secs: limit,
        compliant,
        overrun_secs,
    }
}

/// Evaluates ICT third-party concentration risk in basis points (10_000 bps = 100.00%).
pub fn audit_vendor_concentration(
    vendor_spend_cents: i128,
    total_ict_spend_cents: i128,
    threshold_bps: i128,
) -> Option<VendorConcentrationResult> {
    if vendor_spend_cents < 0 || total_ict_spend_cents <= 0 || threshold_bps <= 0 {
        return None;
    }
    let share_bps = (vendor_spend_cents.checked_mul(10_000)?) / total_ict_spend_cents;
    Some(VendorConcentrationResult {
        vendor_spend_cents,
        total_ict_spend_cents,
        share_bps,
        threshold_bps,
        breach: share_bps > threshold_bps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dora_initial_4h_sla_pass_and_breach() {
        let ok = audit_incident_sla(IncidentStage::InitialNotification, 14_400);
        assert!(ok.compliant);
        assert_eq!(ok.overrun_secs, 0);

        let late = audit_incident_sla(IncidentStage::InitialNotification, 14_401);
        assert!(!late.compliant);
        assert_eq!(late.overrun_secs, 1);
    }

    #[test]
    fn test_dora_72h_and_30d_sla() {
        let mid = audit_incident_sla(IncidentStage::IntermediateReport, 259_200);
        assert!(mid.compliant);
        let fin = audit_incident_sla(IncidentStage::FinalReport, 2_592_001);
        assert!(!fin.compliant);
        assert_eq!(fin.overrun_secs, 1);
    }

    #[test]
    fn test_vendor_concentration_bps() {
        let res = audit_vendor_concentration(32_000_000, 100_000_000, 2_500).unwrap();
        assert_eq!(res.share_bps, 3_200);
        assert!(res.breach);

        let safe = audit_vendor_concentration(25_000_000, 100_000_000, 2_500).unwrap();
        assert_eq!(safe.share_bps, 2_500);
        assert!(!safe.breach);
    }
}
