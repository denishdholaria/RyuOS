//! Autonomous improvement protocol types and validation helpers.

use alloc::{string::String, vec::Vec};

use serde::{Deserialize, Serialize};

/// Areas evaluated during improvement analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImprovementArea {
    CodeQuality,
    Architecture,
    Performance,
    Security,
    DeveloperExperience,
    UserExperience,
}

/// Impact of a finding on the system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImpactLevel {
    Critical,
    High,
    Medium,
    Low,
}

/// Estimated effort to address a finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum EffortLevel {
    Low,
    Medium,
    High,
}

/// Estimated risk while applying a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}

/// Simplified priority bucket for autonomous improvement work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ImprovementPriority {
    P0,
    P1,
    P2,
    P3,
}

/// Baseline state captured before an improvement cycle starts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaselineSnapshot {
    pub architecture: Vec<String>,
    pub functionality: Vec<String>,
    pub performance_metrics: Vec<String>,
    pub security_posture: Vec<String>,
    pub user_experience_flows: Vec<String>,
}

impl BaselineSnapshot {
    /// Returns true when the baseline covers each required dimension.
    pub fn is_complete(&self) -> bool {
        !self.architecture.is_empty()
            && !self.functionality.is_empty()
            && !self.performance_metrics.is_empty()
            && !self.security_posture.is_empty()
            && !self.user_experience_flows.is_empty()
    }
}

/// A discovered issue or enhancement candidate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImprovementFinding {
    pub title: String,
    pub summary: String,
    pub area: ImprovementArea,
    pub impact: ImpactLevel,
    pub effort: EffortLevel,
    pub risk: RiskLevel,
}

impl ImprovementFinding {
    /// Determine the top-level priority bucket.
    pub fn priority(&self) -> ImprovementPriority {
        match self.impact {
            ImpactLevel::Critical => ImprovementPriority::P0,
            ImpactLevel::High => ImprovementPriority::P1,
            ImpactLevel::Medium => ImprovementPriority::P2,
            ImpactLevel::Low => ImprovementPriority::P3,
        }
    }

    fn sort_key(&self) -> (ImprovementPriority, u8) {
        let secondary = self.effort as u8 + self.risk as u8;
        (self.priority(), secondary)
    }
}

/// An atomic task used to implement an improvement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImprovementTask {
    pub title: String,
    pub objective: String,
    pub success_criteria: String,
    pub dependencies: Vec<usize>,
}

impl ImprovementTask {
    fn is_defined(&self) -> bool {
        !self.title.is_empty() && !self.objective.is_empty() && !self.success_criteria.is_empty()
    }
}

/// Validation failures for an improvement plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImprovementPlanError {
    IncompleteBaseline,
    NoFindings,
    NoTasks,
    InvalidTask(usize),
    InvalidDependency { task: usize, dependency: usize },
    NoValidationSteps,
    NoObservabilityChecks,
    NoDocumentationUpdates,
    MissingCompatibilityMitigation,
    SecurityReviewIncomplete,
    DataIntegrityReviewIncomplete,
}

/// Improvement plan representing the full improvement cycle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImprovementPlan {
    pub baseline: BaselineSnapshot,
    pub findings: Vec<ImprovementFinding>,
    pub tasks: Vec<ImprovementTask>,
    pub validation_steps: Vec<String>,
    pub observability_checks: Vec<String>,
    pub documentation_updates: Vec<String>,
    pub backward_compatible: bool,
    pub compatibility_mitigation: Option<String>,
    pub security_reviewed: bool,
    pub data_integrity_reviewed: bool,
}

impl ImprovementPlan {
    /// Return findings ordered by priority and then by safer/lower-effort execution.
    pub fn prioritized_findings(&self) -> Vec<ImprovementFinding> {
        let mut findings = self.findings.clone();
        findings.sort_by_key(ImprovementFinding::sort_key);
        findings
    }

    /// Validate that the plan satisfies the required protocol fields.
    pub fn validate(&self) -> Result<(), ImprovementPlanError> {
        if !self.baseline.is_complete() {
            return Err(ImprovementPlanError::IncompleteBaseline);
        }
        if self.findings.is_empty() {
            return Err(ImprovementPlanError::NoFindings);
        }
        if self.tasks.is_empty() {
            return Err(ImprovementPlanError::NoTasks);
        }
        for (index, task) in self.tasks.iter().enumerate() {
            if !task.is_defined() {
                return Err(ImprovementPlanError::InvalidTask(index));
            }
            for dependency in &task.dependencies {
                if *dependency >= self.tasks.len() || *dependency == index {
                    return Err(ImprovementPlanError::InvalidDependency {
                        task: index,
                        dependency: *dependency,
                    });
                }
            }
        }
        if self.validation_steps.is_empty() {
            return Err(ImprovementPlanError::NoValidationSteps);
        }
        if self.observability_checks.is_empty() {
            return Err(ImprovementPlanError::NoObservabilityChecks);
        }
        if self.documentation_updates.is_empty() {
            return Err(ImprovementPlanError::NoDocumentationUpdates);
        }
        if !self.backward_compatible
            && self
                .compatibility_mitigation
                .as_ref()
                .is_none_or(|mitigation| mitigation.is_empty())
        {
            return Err(ImprovementPlanError::MissingCompatibilityMitigation);
        }
        if !self.security_reviewed {
            return Err(ImprovementPlanError::SecurityReviewIncomplete);
        }
        if !self.data_integrity_reviewed {
            return Err(ImprovementPlanError::DataIntegrityReviewIncomplete);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn complete_baseline() -> BaselineSnapshot {
        BaselineSnapshot {
            architecture: vec![String::from("microkernel"), String::from("ABI crate")],
            functionality: vec![String::from("IPC envelope"), String::from("capabilities")],
            performance_metrics: vec![String::from("boot latency"), String::from("IPC throughput")],
            security_posture: vec![String::from("capability-based access")],
            user_experience_flows: vec![String::from("build"), String::from("QEMU boot")],
        }
    }

    fn valid_plan() -> ImprovementPlan {
        ImprovementPlan {
            baseline: complete_baseline(),
            findings: vec![
                ImprovementFinding {
                    title: String::from("Tight coupling in scheduler"),
                    summary: String::from("Kernel path needs clearer separation of concerns"),
                    area: ImprovementArea::Architecture,
                    impact: ImpactLevel::High,
                    effort: EffortLevel::Medium,
                    risk: RiskLevel::Medium,
                },
                ImprovementFinding {
                    title: String::from("Missing audit trace for protocol changes"),
                    summary: String::from("Improvement decisions should remain auditable"),
                    area: ImprovementArea::Security,
                    impact: ImpactLevel::Critical,
                    effort: EffortLevel::Low,
                    risk: RiskLevel::Low,
                },
            ],
            tasks: vec![
                ImprovementTask {
                    title: String::from("Define protocol types"),
                    objective: String::from("Add shared ABI structs"),
                    success_criteria: String::from(
                        "Consumers can serialize and validate protocol plans",
                    ),
                    dependencies: vec![],
                },
                ImprovementTask {
                    title: String::from("Document governance"),
                    objective: String::from("Describe the protocol and rollout expectations"),
                    success_criteria: String::from(
                        "ADR captures scope, safety, and validation rules",
                    ),
                    dependencies: vec![0],
                },
            ],
            validation_steps: vec![
                String::from("Run crate tests"),
                String::from("Verify protocol validation rejects incomplete plans"),
            ],
            observability_checks: vec![
                String::from("Track test results"),
                String::from("Review logs for regressions"),
            ],
            documentation_updates: vec![
                String::from("Add ADR"),
                String::from("Reference protocol from README"),
            ],
            backward_compatible: true,
            compatibility_mitigation: None,
            security_reviewed: true,
            data_integrity_reviewed: true,
        }
    }

    #[test]
    fn priority_uses_impact_buckets() {
        let critical = ImprovementFinding {
            title: String::from("critical"),
            summary: String::from("critical"),
            area: ImprovementArea::Security,
            impact: ImpactLevel::Critical,
            effort: EffortLevel::High,
            risk: RiskLevel::High,
        };
        let medium = ImprovementFinding {
            title: String::from("medium"),
            summary: String::from("medium"),
            area: ImprovementArea::Performance,
            impact: ImpactLevel::Medium,
            effort: EffortLevel::Low,
            risk: RiskLevel::Low,
        };

        assert_eq!(critical.priority(), ImprovementPriority::P0);
        assert_eq!(medium.priority(), ImprovementPriority::P2);
    }

    #[test]
    fn prioritized_findings_use_effort_and_risk_as_tiebreakers() {
        let mut plan = valid_plan();
        plan.findings.push(ImprovementFinding {
            title: String::from("Lower-risk architecture cleanup"),
            summary: String::from("Smaller refactor"),
            area: ImprovementArea::Architecture,
            impact: ImpactLevel::High,
            effort: EffortLevel::Low,
            risk: RiskLevel::Low,
        });

        let prioritized = plan.prioritized_findings();

        assert_eq!(prioritized[0].priority(), ImprovementPriority::P0);
        assert_eq!(prioritized[1].title, "Lower-risk architecture cleanup");
        assert_eq!(prioritized[2].title, "Tight coupling in scheduler");
    }

    #[test]
    fn validate_accepts_complete_plan() {
        assert_eq!(valid_plan().validate(), Ok(()));
    }

    #[test]
    fn validate_rejects_breaking_plan_without_mitigation() {
        let mut plan = valid_plan();
        plan.backward_compatible = false;

        assert_eq!(
            plan.validate(),
            Err(ImprovementPlanError::MissingCompatibilityMitigation)
        );
    }

    #[test]
    fn serde_round_trip_preserves_plan() {
        let plan = valid_plan();
        let json = serde_json::to_string(&plan).unwrap();
        let decoded: ImprovementPlan = serde_json::from_str(&json).unwrap();

        assert_eq!(decoded, plan);
    }
}
