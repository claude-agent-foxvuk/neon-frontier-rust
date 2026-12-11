//! Сюжетная кампания Neon Frontier: девять миссий в трёх актах
//! (Город → Пляж → Деревня) и бесконечный режим фарма после финала.
//!
//! Прогресс кодируется одним числом `stage` (как в сохранениях V1):
//! миссии переменной длины выложены в плоскую ленту точек; после
//! `ENDLESS_START` идут бесконечные контракты тройками точек по всем
//! трём локациям.

use bevy::prelude::*;

use crate::i18n::Message;

pub const CHAIN_MISSIONS: usize = 9;
pub const WAYPOINT_BONUS: u32 = 100;

pub struct MissionDef {
    pub act: u8,
    pub name: Message,
    /// Реплика-брифинг перед началом миссии.
    pub brief: Message,
    /// Реплика после завершения миссии.
    pub outro: Message,
    pub waypoints: Vec<Vec3>,
    pub reward: u32,
    pub time_limit: f32,
    /// Принудительный уровень розыска на время миссии (погоня).
    pub forced_wanted: Option<u8>,
    /// Враждебные бандиты, которых нужно зачистить.
    pub bandits: usize,
}

/// Акт I — «Уличный старт»: мелкие поручения связного в городе.
fn mission_one() -> MissionDef {
    MissionDef {
        act: 1,
        name: Message::Campaign1Name,
        brief: Message::Campaign1Brief,
        outro: Message::Campaign1Outro,
        waypoints: vec![
            Vec3::new(48.0, 1.3, -48.0),
            Vec3::new(-48.0, 1.3, -96.0),
            Vec3::new(96.0, 1.3, -144.0),
        ],
        reward: 400,
        time_limit: 180.0,
        forced_wanted: None,
        bandits: 0,
    }
}

/// Перехват тачки должника в промзоне и доставка в городской гараж.
fn mission_two() -> MissionDef {
    MissionDef {
        act: 1,
        name: Message::Campaign2Name,
        brief: Message::Campaign2Brief,
        outro: Message::Campaign2Outro,
        waypoints: vec![
            Vec3::new(-288.0, 1.3, -48.0),
            Vec3::new(-192.0, 1.3, 96.0),
            Vec3::new(120.0, 1.3, -72.0),
        ],
        reward: 650,
        time_limit: 165.0,
        forced_wanted: None,
        bandits: 0,
    }
}

/// Вооружённая зачистка точки бандитов и уход от двух звёзд на Пляж.
fn mission_three() -> MissionDef {
    MissionDef {
        act: 1,
        name: Message::Campaign3Name,
        brief: Message::Campaign3Brief,
        outro: Message::Campaign3Outro,
        waypoints: vec![
            Vec3::new(-288.0, 1.3, 144.0),
            Vec3::new(-96.0, 1.3, 288.0),
            Vec3::new(0.0, 1.3, 450.0),
        ],
        reward: 900,
        time_limit: 175.0,
        forced_wanted: Some(2),
        bandits: 4,
    }
}

/// Акт II — «Береговой синдикат»: скоростной заезд вдоль набережной и дюн.
fn mission_four() -> MissionDef {
    MissionDef {
        act: 2,
        name: Message::Campaign4Name,
        brief: Message::Campaign4Brief,
        outro: Message::Campaign4Outro,
        waypoints: vec![
            Vec3::new(288.0, 1.3, 430.0),
            Vec3::new(-288.0, 1.3, 450.0),
            Vec3::new(-144.0, 1.3, 520.0),
            Vec3::new(192.0, 1.3, 545.0),
        ],
        reward: 1100,
        time_limit: 130.0,
        forced_wanted: None,
        bandits: 0,
    }
}

/// Перестрелка у пирса и сбор контрабандных кейсов под огнём.
fn mission_five() -> MissionDef {
    MissionDef {
        act: 2,
        name: Message::Campaign5Name,
        brief: Message::Campaign5Brief,
        outro: Message::Campaign5Outro,
        waypoints: vec![
            Vec3::new(140.0, 1.3, 505.0),
            Vec3::new(80.0, 1.3, 525.0),
            Vec3::new(150.0, 1.3, 550.0),
        ],
        reward: 1350,
        time_limit: 210.0,
        forced_wanted: None,
        bandits: 5,
    }
}

/// Угон спорткара с побережья и побег от усиленной погони в Деревню.
fn mission_six() -> MissionDef {
    MissionDef {
        act: 2,
        name: Message::Campaign6Name,
        brief: Message::Campaign6Brief,
        outro: Message::Campaign6Outro,
        waypoints: vec![
            Vec3::new(240.0, 1.3, 425.0),
            Vec3::new(120.0, 1.3, -200.0),
            Vec3::new(60.0, 1.3, -500.0),
        ],
        reward: 1600,
        time_limit: 150.0,
        forced_wanted: Some(3),
        bandits: 0,
    }
}

/// Акт III — «Провинциальный след»: разборка у водонапорной башни и площади.
fn mission_seven() -> MissionDef {
    MissionDef {
        act: 3,
        name: Message::Campaign7Name,
        brief: Message::Campaign7Brief,
        outro: Message::Campaign7Outro,
        waypoints: vec![
            Vec3::new(140.0, 1.3, -530.0),
            Vec3::new(55.0, 1.3, -548.0),
            Vec3::new(-60.0, 1.3, -530.0),
        ],
        reward: 1900,
        time_limit: 230.0,
        forced_wanted: None,
        bandits: 5,
    }
}

/// Ночной рейс по грунтовкам с грузом и засада на перекрёстке.
fn mission_eight() -> MissionDef {
    MissionDef {
        act: 3,
        name: Message::Campaign8Name,
        brief: Message::Campaign8Brief,
        outro: Message::Campaign8Outro,
        waypoints: vec![
            Vec3::new(-195.0, 1.3, -530.0),
            Vec3::new(-60.0, 1.3, -560.0),
            Vec3::new(165.0, 1.3, -530.0),
        ],
        reward: 2200,
        time_limit: 175.0,
        forced_wanted: None,
        bandits: 3,
    }
}

/// Финал: прорыв из Деревни через Пляж в Даунтаун к базе босса.
fn mission_nine() -> MissionDef {
    MissionDef {
        act: 3,
        name: Message::Campaign9Name,
        brief: Message::Campaign9Brief,
        outro: Message::Campaign9Outro,
        waypoints: vec![
            Vec3::new(-140.0, 1.3, -520.0),
            Vec3::new(0.0, 1.3, 450.0),
            Vec3::new(192.0, 1.3, 384.0),
            Vec3::new(-288.0, 1.3, 24.0),
            Vec3::new(0.0, 1.3, -192.0),
        ],
        reward: 4000,
        time_limit: 320.0,
        forced_wanted: Some(4),
        bandits: 4,
    }
}

/// Опорные точки контрактов — по всем трём локациям.
const CONTRACT_POOL: [Vec3; 13] = [
    Vec3::new(0.0, 1.3, -96.0),
    Vec3::new(144.0, 1.3, -48.0),
    Vec3::new(-144.0, 1.3, 48.0),
    Vec3::new(48.0, 1.3, 96.0),
    Vec3::new(-48.0, 1.3, -144.0),
    Vec3::new(192.0, 1.3, 48.0),
    Vec3::new(-192.0, 1.3, -48.0),
    Vec3::new(0.0, 1.3, 192.0),
    Vec3::new(144.0, 1.3, -192.0),
    Vec3::new(0.0, 1.3, 450.0),
    Vec3::new(288.0, 1.3, 430.0),
    Vec3::new(-60.0, 1.3, -530.0),
    Vec3::new(140.0, 1.3, -530.0),
];

/// Описание миссии по номеру: 0..=8 — кампания, 9+ — бесконечные контракты.
pub fn mission_def(index: usize) -> MissionDef {
    match index {
        0 => mission_one(),
        1 => mission_two(),
        2 => mission_three(),
        3 => mission_four(),
        4 => mission_five(),
        5 => mission_six(),
        6 => mission_seven(),
        7 => mission_eight(),
        8 => mission_nine(),
        _ => contract_def(index - CHAIN_MISSIONS),
    }
}

/// Номера контрактов чередуют опорные точки по трём локациям.
pub fn contract_def(index: usize) -> MissionDef {
    let stride = 3 + index % 3;
    let waypoints: Vec<Vec3> = (0..3)
        .map(|point| {
            CONTRACT_POOL[(index * stride + point * (2 + index % 2)) % CONTRACT_POOL.len()]
        })
        .collect();
    MissionDef {
        act: 3,
        name: Message::MissionContractName,
        brief: Message::MissionContractBrief,
        outro: Message::MissionContractBrief,
        waypoints,
        reward: 250 + (index % 4) as u32 * 100,
        time_limit: 170.0 - (index % 3) as f32 * 15.0,
        forced_wanted: if index % 3 == 2 { Some(2) } else { None },
        bandits: 0,
    }
}

/// Полный план для заданного прогресса: какая миссия и какая точка сейчас.
pub struct StagePlan {
    pub mission_index: usize,
    pub waypoint: usize,
    pub endless: bool,
}

/// Начальная позиция каждой миссии в плоской ленте точек.
pub fn mission_start(mission_index: usize) -> usize {
    let mut offset = 0;
    for index in 0..mission_index.min(CHAIN_MISSIONS) {
        offset += mission_def(index).waypoints.len();
    }
    if mission_index > CHAIN_MISSIONS {
        offset = ENDLESS_START + (mission_index - CHAIN_MISSIONS - 1) * 3;
    }
    offset
}

pub fn stage_plan(stage: usize) -> StagePlan {
    if stage >= ENDLESS_START {
        let contract = (stage - ENDLESS_START) / 3;
        return StagePlan {
            mission_index: CHAIN_MISSIONS + contract,
            waypoint: (stage - ENDLESS_START) % 3,
            endless: true,
        };
    }
    let mut offset = 0;
    for index in 0..CHAIN_MISSIONS {
        let length = mission_def(index).waypoints.len();
        if stage < offset + length {
            return StagePlan {
                mission_index: index,
                waypoint: stage - offset,
                endless: false,
            };
        }
        offset += length;
    }
    StagePlan {
        mission_index: 0,
        waypoint: 0,
        endless: false,
    }
}

/// Конец кампании (3+3+3+4+3+3+3+3+5 = 30 точек) = старт бесконечного режима.
pub const ENDLESS_START: usize = 30;

pub const fn endless_start() -> usize {
    ENDLESS_START
}

pub fn stage_for(mission_index: usize, waypoint: usize) -> usize {
    if mission_index >= CHAIN_MISSIONS {
        return endless_start() + (mission_index - CHAIN_MISSIONS) * 3 + waypoint;
    }
    mission_start(mission_index) + waypoint
}

/// Текущая цель игрока.
pub fn current_target(stage: usize) -> Vec3 {
    let plan = stage_plan(stage);
    let def = mission_def(plan.mission_index);
    def.waypoints
        .get(plan.waypoint)
        .copied()
        .unwrap_or(Vec3::ZERO)
}

/// Название текущей миссии с номером; в бесконечном режиме — номер контракта.
pub fn mission_title(lang: crate::i18n::Language, stage: usize) -> String {
    let plan = stage_plan(stage);
    let def = mission_def(plan.mission_index);
    if plan.endless {
        let contract = plan.mission_index - CHAIN_MISSIONS + 1;
        crate::i18n::t(lang, def.name).replace("{}", &contract.to_string())
    } else {
        format!(
            "{} — {}/{}",
            crate::i18n::t(lang, def.name),
            plan.mission_index + 1,
            CHAIN_MISSIONS
        )
    }
}

/// Плашка «Акт I • Миссия 2/9» (или номер контракта в бесконечном режиме).
pub fn mission_badge(lang: crate::i18n::Language, stage: usize) -> String {
    use crate::i18n::t;
    let plan = stage_plan(stage);
    let def = mission_def(plan.mission_index);
    if plan.endless {
        let contract = plan.mission_index - CHAIN_MISSIONS + 1;
        return format!(
            "{} {}",
            t(lang, crate::i18n::Message::ContractShort),
            contract
        );
    }
    let roman = match def.act {
        1 => "I",
        2 => "II",
        _ => "III",
    };
    format!(
        "{} {} • {} {}/{}",
        t(lang, crate::i18n::Message::ActLabel),
        roman,
        t(lang, crate::i18n::Message::MissionLabel),
        plan.mission_index + 1,
        CHAIN_MISSIONS
    )
}

/// План прохождения точки: новый прогресс, награда и событие.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StageEvent {
    Waypoint,
    MissionComplete,
    EndlessStarted,
    ContractComplete,
}

pub fn advance_stage(stage: usize) -> (usize, u32, StageEvent) {
    let plan = stage_plan(stage);
    let def = mission_def(plan.mission_index);
    let next_waypoint = plan.waypoint + 1;
    let mut reward = WAYPOINT_BONUS;
    if next_waypoint < def.waypoints.len() {
        return (stage + 1, reward, StageEvent::Waypoint);
    }
    // Миссия завершена.
    reward += def.reward;
    let next_stage = stage + 1;
    let event = if plan.endless {
        StageEvent::ContractComplete
    } else if plan.mission_index + 1 == CHAIN_MISSIONS {
        StageEvent::EndlessStarted
    } else {
        StageEvent::MissionComplete
    };
    (next_stage, reward, event)
}

/// Сброс при истечении таймера: первая точка текущей миссии.
pub fn restart_stage(stage: usize) -> usize {
    let plan = stage_plan(stage);
    stage_for(plan.mission_index, 0)
}

/// Прогресс внутри текущей миссии для полосы HUD (0..1).
pub fn waypoint_progress(stage: usize) -> f32 {
    let plan = stage_plan(stage);
    let length = mission_def(plan.mission_index).waypoints.len().max(1);
    plan.waypoint as f32 / length as f32
}

pub fn mission_timer(stage: usize) -> f32 {
    mission_def(stage_plan(stage).mission_index).time_limit
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_points_in_city(def: &MissionDef) -> bool {
        def.waypoints
            .iter()
            .all(|point| point.x.abs() <= 390.0 && point.z.abs() < 402.0 && point.z > -405.0)
    }

    fn has_beach_point(def: &MissionDef) -> bool {
        def.waypoints.iter().any(|point| point.z >= 402.0)
    }

    fn has_village_point(def: &MissionDef) -> bool {
        def.waypoints.iter().any(|point| point.z <= -450.0)
    }

    #[test]
    fn campaign_is_nine_missions_in_three_acts() {
        assert_eq!(CHAIN_MISSIONS, 9);
        for index in 0..CHAIN_MISSIONS {
            assert_eq!(mission_def(index).act, (index / 3 + 1) as u8);
        }
        assert_eq!(ENDLESS_START, 30);
        let finale_start = stage_for(8, 0);
        let (stage, reward, event) = advance_stage(stage_for(8, 4));
        assert_eq!(event, StageEvent::EndlessStarted);
        assert!(reward > 3000);
        assert!(stage_plan(stage).endless);
        assert_eq!(stage_plan(finale_start).mission_index, 8);
    }

    #[test]
    fn acts_move_from_city_to_beach_to_village() {
        // Акт I живёт в городе; третья миссия уводит на пляж.
        assert!(all_points_in_city(&mission_one()));
        assert!(all_points_in_city(&mission_two()));
        let m3 = mission_three();
        assert!(m3.waypoints[0].z < 402.0, "миссия 3 стартует в городе");
        assert!(has_beach_point(&m3), "миссия 3 уходит на пляж");
        // Акт II — пляж; шестая увозит в деревню.
        assert!(mission_four().waypoints.iter().all(|p| p.z >= 402.0));
        assert!(mission_five().waypoints.iter().all(|p| p.z >= 402.0));
        let m6 = mission_six();
        assert!(m6.waypoints[0].z >= 402.0, "миссия 6 стартует на побережье");
        assert!(has_village_point(&m6), "миссия 6 увозит в деревню");
        // Акт III — деревня; финал проходит через все три региона.
        assert!(mission_seven().waypoints.iter().all(|p| p.z <= -450.0));
        assert!(mission_eight().waypoints.iter().all(|p| p.z <= -450.0));
        let finale = mission_nine();
        assert!(has_village_point(&finale));
        assert!(has_beach_point(&finale));
        assert!(
            finale
                .waypoints
                .iter()
                .any(|p| p.z.abs() < 402.0 && p.z > -405.0)
        );
    }

    #[test]
    fn mission_badge_shows_act_and_number() {
        let badge = mission_badge(crate::i18n::Language::English, stage_for(1, 0));
        assert!(badge.contains("Act I"), "{badge}");
        assert!(badge.contains("2/9"), "{badge}");
        let finale = mission_badge(crate::i18n::Language::Russian, stage_for(8, 0));
        assert!(finale.contains("Акт III"), "{finale}");
        let contract = mission_badge(crate::i18n::Language::English, endless_start() + 3);
        assert!(!contract.is_empty());
    }

    #[test]
    fn missions_are_varied_in_length_and_rewards_grow() {
        let lengths: Vec<_> = (0..CHAIN_MISSIONS)
            .map(|index| mission_def(index).waypoints.len())
            .collect();
        assert_eq!(lengths, vec![3, 3, 3, 4, 3, 3, 3, 3, 5]);
        assert!(mission_def(0).reward < mission_def(8).reward);
        assert_eq!(mission_def(2).bandits, 4);
        assert_eq!(mission_def(2).forced_wanted, Some(2));
        assert_eq!(mission_def(5).forced_wanted, Some(3));
        assert_eq!(mission_def(8).forced_wanted, Some(4));
        assert!(mission_def(4).bandits >= 5);
    }

    #[test]
    fn endless_mode_cycles_contracts_forever() {
        let start = endless_start();
        let plan = stage_plan(start);
        assert!(plan.endless);
        assert_eq!(plan.mission_index, CHAIN_MISSIONS);
        let (stage, reward, event) = advance_stage(start + 2);
        assert_eq!(event, StageEvent::ContractComplete);
        assert!(reward > WAYPOINT_BONUS);
        assert_eq!(stage_plan(stage).mission_index, CHAIN_MISSIONS + 1);
        let far = endless_start() + 3 * 40 + 1;
        assert!(stage_plan(far).endless);
        assert!(current_target(far).is_finite());
    }

    #[test]
    fn waypoint_targets_follow_each_mission() {
        assert_eq!(current_target(0), mission_one().waypoints[0]);
        assert_eq!(
            current_target(stage_for(2, 0)),
            mission_three().waypoints[0]
        );
        assert_eq!(current_target(stage_for(8, 4)), mission_nine().waypoints[4]);
    }

    #[test]
    fn timer_expiry_restarts_only_the_current_mission() {
        assert_eq!(restart_stage(1), 0);
        assert_eq!(restart_stage(stage_for(8, 3)), stage_for(8, 0));
        let far = endless_start() + 3 * 5 + 2;
        assert_eq!(restart_stage(far), endless_start() + 3 * 5);
    }

    #[test]
    fn contracts_vary_by_index_and_stay_inside_the_map() {
        let first = contract_def(0);
        let second = contract_def(1);
        assert_ne!(first.waypoints, second.waypoints);
        for index in 0..12 {
            let def = contract_def(index);
            for point in def.waypoints {
                assert!(point.x.abs() <= 384.0 && point.z.abs() <= 560.0 && point.z >= -560.0);
            }
            assert!(def.time_limit > 0.0);
        }
    }

    #[test]
    fn stage_encoding_round_trips_through_the_save_integer() {
        for stage in [0, 2, 3, 8, 12, 20, 29, 30, 36, 60] {
            let plan = stage_plan(stage);
            assert_eq!(stage_for(plan.mission_index, plan.waypoint), stage);
        }
    }

    #[test]
    fn mission_texts_exist_for_every_language() {
        for lang in crate::i18n::Language::ALL {
            for index in 0..CHAIN_MISSIONS {
                let stage = stage_for(index, 0);
                assert!(!mission_title(lang, stage).is_empty());
                assert!(!mission_badge(lang, stage).is_empty());
                let def = mission_def(index);
                assert!(!crate::i18n::t(lang, def.name).is_empty());
                assert!(!crate::i18n::t(lang, def.brief).is_empty());
                assert!(!crate::i18n::t(lang, def.outro).is_empty());
            }
        }
    }

    #[test]
    fn waypoint_progress_counts_up_within_each_mission() {
        assert_eq!(waypoint_progress(0), 0.0);
        assert!((waypoint_progress(1) - 1.0 / 3.0).abs() < 1.0e-5);
        assert_eq!(waypoint_progress(stage_for(3, 0)), 0.0);
    }
}
