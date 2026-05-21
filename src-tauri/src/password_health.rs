use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PasswordStrength {
    VeryWeak,
    Weak,
    Medium,
    Strong,
    VeryStrong,
}

impl PasswordStrength {
    pub fn as_str(&self) -> &'static str {
        match self {
            PasswordStrength::VeryWeak => "very_weak",
            PasswordStrength::Weak => "weak",
            PasswordStrength::Medium => "medium",
            PasswordStrength::Strong => "strong",
            PasswordStrength::VeryStrong => "very_strong",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            PasswordStrength::VeryWeak => "非常弱",
            PasswordStrength::Weak => "弱",
            PasswordStrength::Medium => "中等",
            PasswordStrength::Strong => "强",
            PasswordStrength::VeryStrong => "非常强",
        }
    }

    pub fn score(&self) -> u8 {
        match self {
            PasswordStrength::VeryWeak => 1,
            PasswordStrength::Weak => 2,
            PasswordStrength::Medium => 3,
            PasswordStrength::Strong => 4,
            PasswordStrength::VeryStrong => 5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordAnalysis {
    pub id: i64,
    pub website: String,
    pub username: String,
    pub strength: PasswordStrength,
    pub score: u8,
    pub length: usize,
    pub has_uppercase: bool,
    pub has_lowercase: bool,
    pub has_digits: bool,
    pub has_special: bool,
    pub is_duplicate: bool,
    pub is_common: bool,
    pub issues: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthCheckResult {
    pub total_passwords: usize,
    pub average_score: f32,
    pub overall_grade: String,
    pub strength_distribution: HashMap<String, usize>,
    pub duplicated_passwords: Vec<Vec<i64>>,
    pub weak_passwords: Vec<i64>,
    pub analyses: Vec<PasswordAnalysis>,
}

const COMMON_PASSWORDS: [&str; 25] = [
    "password", "123456", "12345678", "qwerty", "abc123",
    "monkey", "1234567", "letmein", "trustno1", "dragon",
    "baseball", "iloveyou", "master", "sunshine", "ashley",
    "bailey", "passw0rd", "shadow", "123123", "654321",
    "superman", "qazwsx", "michael", "football", "welcome",
];

pub fn analyze_password(password: &str) -> (PasswordStrength, u8, Vec<String>) {
    let mut score = 0u8;
    let mut issues = Vec::new();

    let len = password.len();

    if len < 8 {
        issues.push("密码长度小于8个字符".to_string());
    } else if len >= 8 && len < 12 {
        score += 1;
    } else if len >= 12 && len < 16 {
        score += 2;
    } else {
        score += 3;
    }

    let has_uppercase = password.chars().any(|c| c.is_ascii_uppercase());
    let has_lowercase = password.chars().any(|c| c.is_ascii_lowercase());
    let has_digits = password.chars().any(|c| c.is_ascii_digit());
    let has_special = password.chars().any(|c| !c.is_ascii_alphanumeric());

    if has_uppercase {
        score += 1;
    } else {
        issues.push("缺少大写字母".to_string());
    }

    if has_lowercase {
        score += 1;
    } else {
        issues.push("缺少小写字母".to_string());
    }

    if has_digits {
        score += 1;
    } else {
        issues.push("缺少数字".to_string());
    }

    if has_special {
        score += 1;
    } else {
        issues.push("缺少特殊字符".to_string());
    }

    let is_common = COMMON_PASSWORDS.contains(&password.to_lowercase().as_str());
    if is_common {
        score = score.saturating_sub(3);
        issues.push("使用了常见密码".to_string());
    }

    let strength = if score <= 1 {
        PasswordStrength::VeryWeak
    } else if score <= 2 {
        PasswordStrength::Weak
    } else if score <= 4 {
        PasswordStrength::Medium
    } else if score <= 5 {
        PasswordStrength::Strong
    } else {
        PasswordStrength::VeryStrong
    };

    (strength, score.min(5), issues)
}

pub fn analyze_passwords(
    passwords: &[(i64, String, String, String)],
) -> HealthCheckResult {
    let mut analyses = Vec::new();
    let mut password_map: HashMap<String, Vec<i64>> = HashMap::new();
    let mut strength_distribution: HashMap<String, usize> = HashMap::new();

    strength_distribution.insert("very_weak".to_string(), 0);
    strength_distribution.insert("weak".to_string(), 0);
    strength_distribution.insert("medium".to_string(), 0);
    strength_distribution.insert("strong".to_string(), 0);
    strength_distribution.insert("very_strong".to_string(), 0);

    for (id, website, username, password) in passwords {
        password_map
            .entry(password.clone())
            .or_insert_with(Vec::new)
            .push(*id);

        let (strength, score, issues) = analyze_password(password);

        let is_common = COMMON_PASSWORDS.contains(&password.to_lowercase().as_str());

        let analysis = PasswordAnalysis {
            id: *id,
            website: website.clone(),
            username: username.clone(),
            strength: strength.clone(),
            score,
            length: password.len(),
            has_uppercase: password.chars().any(|c| c.is_ascii_uppercase()),
            has_lowercase: password.chars().any(|c| c.is_ascii_lowercase()),
            has_digits: password.chars().any(|c| c.is_ascii_digit()),
            has_special: password.chars().any(|c| !c.is_ascii_alphanumeric()),
            is_duplicate: false,
            is_common,
            issues,
        };

        *strength_distribution.get_mut(strength.as_str()).unwrap() += 1;
        analyses.push(analysis);
    }

    let duplicated_passwords: Vec<Vec<i64>> = password_map
        .values()
        .filter(|ids| ids.len() > 1)
        .cloned()
        .collect();

    let duplicate_ids: std::collections::HashSet<i64> = duplicated_passwords
        .iter()
        .flatten()
        .cloned()
        .collect();

    for analysis in &mut analyses {
        if duplicate_ids.contains(&analysis.id) {
            analysis.is_duplicate = true;
            if !analysis.issues.iter().any(|i| i == "密码重复使用") {
                analysis.issues.push("密码重复使用".to_string());
            }
        }
    }

    let weak_passwords: Vec<i64> = analyses
        .iter()
        .filter(|a| {
            matches!(a.strength, PasswordStrength::VeryWeak | PasswordStrength::Weak)
                || a.is_duplicate
                || a.is_common
        })
        .map(|a| a.id)
        .collect();

    let total_score: u32 = analyses.iter().map(|a| a.score as u32).sum();
    let average_score = if !analyses.is_empty() {
        total_score as f32 / analyses.len() as f32
    } else {
        0.0
    };

    let overall_grade = if average_score >= 4.5 {
        "A+".to_string()
    } else if average_score >= 4.0 {
        "A".to_string()
    } else if average_score >= 3.5 {
        "B+".to_string()
    } else if average_score >= 3.0 {
        "B".to_string()
    } else if average_score >= 2.5 {
        "C+".to_string()
    } else if average_score >= 2.0 {
        "C".to_string()
    } else if average_score >= 1.5 {
        "D".to_string()
    } else {
        "F".to_string()
    };

    HealthCheckResult {
        total_passwords: analyses.len(),
        average_score,
        overall_grade,
        strength_distribution,
        duplicated_passwords,
        weak_passwords,
        analyses,
    }
}

pub fn get_grade_color(grade: &str) -> &'static str {
    match grade {
        "A+" | "A" => "#27ae60",
        "B+" | "B" => "#2ecc71",
        "C+" | "C" => "#f39c12",
        "D" => "#e67e22",
        _ => "#e74c3c",
    }
}
