//! Which PHP platform a site is written on: PHP alone (`pure`), or a framework. Each has its own
//! layer in the converter (its entry, templates, database, request and session as phs's); the
//! reader and the language's conversion are the same for all. Done now: `pure` and `yii` (the
//! owner, 2026-12-13: "ลองเอา pure php และ yii ก่อน ส่วนตัวอื่น ค่อยเพิ่มเติมทีหลัง ถ้ามีเสียงเรียกร้อง");
//! the rest are known by name, said, and converted as `pure` with their framework's parts left
//! for a person (never left out without a word).

use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Pure,
    Yii,
    Laravel,
    CodeIgniter,
    Symfony,
    WordPress,
    CakePHP,
    Slim,
    Laminas,
    Drupal,
    Joomla,
}

impl Platform {
    pub const ALL: &'static [Platform] =
        &[Platform::Pure, Platform::Yii, Platform::Laravel, Platform::CodeIgniter, Platform::Symfony, Platform::WordPress, Platform::CakePHP, Platform::Slim, Platform::Laminas, Platform::Drupal, Platform::Joomla];

    /// Its name on the command line (`--platform yii`).
    pub fn name(self) -> &'static str {
        match self {
            Platform::Pure => "pure",
            Platform::Yii => "yii",
            Platform::Laravel => "laravel",
            Platform::CodeIgniter => "codeigniter",
            Platform::Symfony => "symfony",
            Platform::WordPress => "wordpress",
            Platform::CakePHP => "cakephp",
            Platform::Slim => "slim",
            Platform::Laminas => "laminas",
            Platform::Drupal => "drupal",
            Platform::Joomla => "joomla",
        }
    }

    /// As people call it.
    pub fn title(self) -> &'static str {
        match self {
            Platform::Pure => "PHP ล้วน (pure PHP)",
            Platform::Yii => "Yii 2",
            Platform::Laravel => "Laravel",
            Platform::CodeIgniter => "CodeIgniter",
            Platform::Symfony => "Symfony",
            Platform::WordPress => "WordPress",
            Platform::CakePHP => "CakePHP",
            Platform::Slim => "Slim",
            Platform::Laminas => "Laminas / Zend",
            Platform::Drupal => "Drupal",
            Platform::Joomla => "Joomla",
        }
    }

    pub fn from_name(name: &str) -> Option<Platform> {
        let n = name.trim().to_ascii_lowercase();
        let n = match n.as_str() {
            "php" | "plain" | "none" => "pure",
            "yii2" => "yii",
            "ci" | "ci4" | "ci3" => "codeigniter",
            "wp" => "wordpress",
            "cake" => "cakephp",
            "zend" => "laminas",
            other => other,
        };
        Platform::ALL.iter().copied().find(|p| p.name() == n)
    }

    /// Whether the converter has this platform's own layer yet.
    pub fn ready(self) -> bool {
        matches!(self, Platform::Pure | Platform::Yii)
    }
}

/// What the site's files say it is, and why; `pure` with no reason when nothing says otherwise.
pub fn detect(root: &Path) -> (Platform, Option<String>) {
    let read = |name: &str| std::fs::read_to_string(root.join(name)).unwrap_or_default();
    let composer = read("composer.json") + &read("composer.lock");
    // the framework's own package, the most telling first
    let by_package: &[(&str, Platform)] = &[
        ("\"laravel/framework\"", Platform::Laravel),
        ("\"yiisoft/yii2\"", Platform::Yii),
        ("\"codeigniter4/framework\"", Platform::CodeIgniter),
        ("\"codeigniter/framework\"", Platform::CodeIgniter),
        ("\"cakephp/cakephp\"", Platform::CakePHP),
        ("\"symfony/framework-bundle\"", Platform::Symfony),
        ("\"slim/slim\"", Platform::Slim),
        ("\"laminas/laminas-mvc\"", Platform::Laminas),
        ("\"zendframework/zendframework\"", Platform::Laminas),
        ("\"drupal/core\"", Platform::Drupal),
        ("\"johnpbloch/wordpress\"", Platform::WordPress),
    ];
    for (pkg, p) in by_package {
        if composer.contains(pkg) {
            return (*p, Some(format!("composer: {}", pkg.trim_matches('"'))));
        }
    }
    // files the platform always has
    let by_file: &[(&str, Platform)] = &[
        ("wp-config.php", Platform::WordPress),
        ("wp-includes/version.php", Platform::WordPress),
        ("artisan", Platform::Laravel),
        ("system/core/CodeIgniter.php", Platform::CodeIgniter),
        ("yii", Platform::Yii),
        ("vendor/yiisoft/yii2/BaseYii.php", Platform::Yii),
        ("bin/console", Platform::Symfony),
        ("core/lib/Drupal.php", Platform::Drupal),
        ("libraries/src/Version.php", Platform::Joomla),
        ("bin/cake", Platform::CakePHP),
    ];
    for (file, p) in by_file {
        if root.join(file).is_file() {
            return (*p, Some(format!("file: {file}")));
        }
    }
    (Platform::Pure, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_what_a_site_says() {
        assert_eq!(Platform::from_name("Yii2"), Some(Platform::Yii));
        assert_eq!(Platform::from_name("php"), Some(Platform::Pure));
        assert_eq!(Platform::from_name("cobol"), None);
        assert!(Platform::Pure.ready() && Platform::Yii.ready() && !Platform::Laravel.ready());
        let dir = std::env::temp_dir().join(format!("phs-convert-platform-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(detect(&dir), (Platform::Pure, None));
        std::fs::write(dir.join("composer.json"), r#"{"require": {"php": ">=7.4", "yiisoft/yii2": "~2.0.14"}}"#).unwrap();
        assert_eq!(detect(&dir).0, Platform::Yii);
        std::fs::write(dir.join("composer.json"), "{}").unwrap();
        std::fs::write(dir.join("wp-config.php"), "<?php").unwrap();
        assert_eq!(detect(&dir).0, Platform::WordPress);
        let _ = std::fs::remove_dir_all(dir);
    }
}
