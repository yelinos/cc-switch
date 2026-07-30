mod common;

use std::sync::Arc;

use pi_switch_lib::{AppType, Database, InstalledSkill, SkillApps, SkillService};

#[test]
fn skill_sync_targets_pi_and_omp_only() {
    let _guard = common::test_mutex().lock().unwrap();
    let home = common::reset_test_home();
    let db = Arc::new(Database::memory().unwrap());

    let ssot = SkillService::get_ssot_dir().unwrap().join("demo-skill");
    std::fs::create_dir_all(&ssot).unwrap();
    std::fs::write(
        ssot.join("SKILL.md"),
        "---\nname: Demo\ndescription: Test\n---\n",
    )
    .unwrap();

    db.save_skill(&InstalledSkill {
        id: "demo".into(),
        name: "Demo".into(),
        description: Some("Test".into()),
        directory: "demo-skill".into(),
        repo_owner: None,
        repo_name: None,
        repo_branch: None,
        readme_url: None,
        apps: SkillApps::default(),
        installed_at: 1,
        content_hash: None,
        updated_at: 0,
    })
    .unwrap();

    SkillService::toggle_app(&db, "demo", &AppType::Pi, true).unwrap();
    SkillService::toggle_app(&db, "demo", &AppType::Omp, true).unwrap();
    assert!(home.join(".pi/agent/skills/demo-skill/SKILL.md").exists());
    assert!(home.join(".omp/agent/skills/demo-skill/SKILL.md").exists());
    let apps = &db.get_installed_skill("demo").unwrap().unwrap().apps;
    assert!(apps.pi && apps.omp);
}
