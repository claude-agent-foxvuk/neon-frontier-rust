//! Цепочка миссий и бесконечный режим фарма.
//!
//! Прогресс кодируется одним числом `stage` (как в сохранениях V1):
//! 0..=2 — первая миссия (по точкам), 3..=5 — вторая, 6 и дальше —
//! бесконечные контракты тройками точек. Старые сохранения с `stage` 0..=2
//! читаются как первая миссия — миграция не требуется.

use bevy::prelude::*;

use crate::i18n::Message;

pub const CHAIN_MISSIONS: usize = 2;
pub const WAYPOINTS_PER_MISSION: usize = 3;
pub const WAYPOINT_BONUS: u32 = 100;
pub const ENDLESS_START: usize = CHAIN_MISSIONS * WAYPOINTS_PER_MISSION;

pub struct MissionDef {
    pub name: Message,
    pub brief: Message,
    pub waypoints: [Vec3; WAYPOINTS_PER_MISSION],
    pub reward: u32,
    pub time_limit: f32,
}

const MISSION_ONE: MissionDef = MissionDef {
    name: Message::MissionDeliveryName,
    brief: Message::MissionDeliveryBrief,
    waypoints: [
        Vec3::new(96.0, 1.3, 0.0),
        Vec3::new(96.0, 1.3, -144.0),
        Vec3::new(-144.0, 1.3, -144.0),
    ],
    reward: 450,
    time_limit: 180.0,
};

const MISSION_TWO: MissionDef = MissionDef {
    name: Message::MissionNightName,
    brief: Message::MissionNightBrief,
    waypoints: [
        Vec3::new(-96.0, 1.3, 0.0),
        Vec3::new(-96.0, 1.3, 144.0),
        Vec3::new(144.0, 1.3, 144.0),
    ],
    reward: 650,
    time_limit: 150.0,
};

/// Опорные точки контрактов — перекрёстки по всей карте.
const CONTRACT_POOL: [Vec3; 9] = [
    Vec3::new(0.0, 1.3, -96.0),
    Vec3::new(144.0, 1.3, -48.0),
    Vec3::new(-144.0, 1.3, 48.0),
    Vec3::new(48.0, 1.3, 96.0),
    Vec3::new(-48.0, 1.3, -144.0),
    Vec3::new(192.0, 1.3, 48.0),
    Vec3::new(-192.0, 1.3, -48.0),
    Vec3::new(0.0, 1.3, 192.0),
    Vec3::new(144.0, 1.3, -192.0),
];

/// Описание миссии по номеру: 0 и 1 — цепочка, 2+ — бесконечные контракты.
pub fn mission_def(index: usize) -> MissionDef {
    match index {
        0 => mission_one(),
        1 => mission_two(),
        _ => contract_def(index - CHAIN_MISSIONS),
    }
}

fn mission_one() -> MissionDef {
    MissionDef {
        name: MISSION_ONE.name,
        brief: MISSION_ONE.brief,
        waypoints: MISSION_ONE.waypoints,
        reward: MISSION_ONE.reward,
        time_limit: MISSION_ONE.time_limit,
    }
}

fn mission_two() -> MissionDef {
    MissionDef {
        name: MISSION_TWO.name,
        brief: MISSION_TWO.brief,
        waypoints: MISSION_TWO.waypoints,
        reward: MISSION_TWO.reward,
        time_limit: MISSION_TWO.time_limit,
    }
}

/// Номера контрактов чередуют опорные точки, чтобы каждый маршрут был новым.
pub fn contract_def(index: usize) -> MissionDef {
    let stride = 3 + index % 3;
    let waypoints = std::array::from_fn(|point| {
        CONTRACT_POOL[(index * stride + point * (2 + index % 2)) % CONTRACT_POOL.len()]
    });
    MissionDef {
        name: Message::MissionContractName,
        brief: Message::MissionContractBrief,
        waypoints,
        reward: 250 + (index % 4) as u32 * 100,
        time_limit: 170.0 - (index % 3) as f32 * 15.0,
    }
}

/// Полный план для заданного прогресса: какая миссия и какая точка сейчас.
pub struct StagePlan {
    pub mission_index: usize,
    pub waypoint: usize,
    pub endless: bool,
}

pub fn stage_plan(stage: usize) -> StagePlan {
    if stage < ENDLESS_START {
        StagePlan {
            mission_index: stage / WAYPOINTS_PER_MISSION,
            waypoint: stage % WAYPOINTS_PER_MISSION,
            endless: false,
        }
    } else {
        StagePlan {
            mission_index: CHAIN_MISSIONS + (stage - ENDLESS_START) / WAYPOINTS_PER_MISSION,
            waypoint: (stage - ENDLESS_START) % WAYPOINTS_PER_MISSION,
            endless: true,
        }
    }
}

pub fn stage_for(mission_index: usize, waypoint: usize) -> usize {
    mission_index * WAYPOINTS_PER_MISSION + waypoint
}

/// Текущая цель игрока.
pub fn current_target(stage: usize) -> Vec3 {
    let plan = stage_plan(stage);
    mission_def(plan.mission_index).waypoints[plan.waypoint]
}

/// Название текущей миссии с номером контракта в бесконечном режиме.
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
    if next_waypoint < WAYPOINTS_PER_MISSION {
        return (stage + 1, reward, StageEvent::Waypoint);
    }
    // Миссия завершена.
    reward += def.reward;
    let next_stage = stage + 1;
    let event = if plan.endless {
        StageEvent::ContractComplete
    } else if stage_plan(next_stage).endless {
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
    stage_plan(stage).waypoint as f32 / WAYPOINTS_PER_MISSION as f32
}

pub fn mission_timer(stage: usize) -> f32 {
    mission_def(stage_plan(stage).mission_index).time_limit
}

pub fn status_line(lang: crate::i18n::Language, stage: usize) -> String {
    let plan = stage_plan(stage);
    if plan.endless {
        crate::i18n::t(lang, Message::MissionEndlessStatus).to_string()
    } else {
        crate::i18n::t(lang, Message::MissionChainStatus)
            .replace("{}", &(plan.mission_index + 1).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chain_walks_through_both_missions_then_enters_endless() {
        assert_eq!(stage_plan(0).mission_index, 0);
        assert_eq!(stage_plan(2).waypoint, 2);
        assert!(!stage_plan(5).endless);
        let (stage, reward, event) = advance_stage(2);
        assert_eq!(stage, 3);
        assert_eq!(event, StageEvent::MissionComplete);
        assert_eq!(reward, WAYPOINT_BONUS + MISSION_ONE.reward);
        let (stage, reward, event) = advance_stage(5);
        assert_eq!(stage, ENDLESS_START);
        assert_eq!(event, StageEvent::EndlessStarted);
        assert_eq!(reward, WAYPOINT_BONUS + MISSION_TWO.reward);
    }

    #[test]
    fn endless_mode_cycles_contracts_forever() {
        let plan = stage_plan(ENDLESS_START);
        assert!(plan.endless);
        assert_eq!(plan.mission_index, CHAIN_MISSIONS);
        assert_eq!(plan.waypoint, 0);
        let (stage, reward, event) = advance_stage(ENDLESS_START + 2);
        assert_eq!(event, StageEvent::ContractComplete);
        assert!(reward > WAYPOINT_BONUS);
        assert_eq!(stage_plan(stage).mission_index, CHAIN_MISSIONS + 1);
        // Цикл не имеет конца: после десятков контрактов маршрут всё ещё определён.
        let far = ENDLESS_START + 3 * 40 + 1;
        assert!(stage_plan(far).endless);
        assert!(current_target(far).is_finite());
    }

    #[test]
    fn waypoints_are_distinct_and_targets_follow_them() {
        for index in 0..CHAIN_MISSIONS {
            let def = mission_def(index);
            assert_ne!(def.waypoints[0], def.waypoints[1]);
            assert_ne!(def.waypoints[1], def.waypoints[2]);
        }
        assert_eq!(current_target(0), MISSION_ONE.waypoints[0]);
        assert_eq!(current_target(3), MISSION_TWO.waypoints[0]);
    }

    #[test]
    fn timer_expiry_restarts_only_the_current_mission() {
        assert_eq!(restart_stage(1), 0);
        assert_eq!(restart_stage(4), 3);
        let far = ENDLESS_START + 3 * 5 + 2;
        assert_eq!(restart_stage(far), ENDLESS_START + 3 * 5);
    }

    #[test]
    fn contracts_vary_by_index_and_stay_inside_the_map() {
        let first = contract_def(0);
        let second = contract_def(1);
        assert_ne!(first.waypoints, second.waypoints);
        for index in 0..12 {
            let def = contract_def(index);
            for point in def.waypoints {
                assert!(point.x.abs() <= 192.0 && point.z.abs() <= 192.0);
            }
            assert!(def.time_limit > 0.0);
            assert!(def.reward >= WAYPOINT_BONUS);
        }
    }

    #[test]
    fn old_saves_with_small_stages_map_into_the_first_mission() {
        // V1-сохранения хранили stage 0..=2 — они читаются как первая миссия.
        for stage in 0..3 {
            let plan = stage_plan(stage);
            assert_eq!(plan.mission_index, 0);
            assert!(!plan.endless);
        }
    }

    #[test]
    fn stage_encoding_round_trips_through_the_save_integer() {
        for stage in [0, 2, 3, 5, 6, 9, 21] {
            let plan = stage_plan(stage);
            assert_eq!(stage_for(plan.mission_index, plan.waypoint), stage);
        }
    }

    #[test]
    fn waypoint_progress_counts_up_within_each_mission() {
        assert_eq!(waypoint_progress(0), 0.0);
        assert!((waypoint_progress(1) - 1.0 / 3.0).abs() < 1.0e-5);
        assert_eq!(waypoint_progress(3), 0.0);
        assert_eq!(waypoint_progress(ENDLESS_START + 2), 2.0 / 3.0);
    }

    #[test]
    fn mission_texts_exist_for_every_language() {
        for lang in crate::i18n::Language::ALL {
            assert!(!mission_title(lang, 0).is_empty());
            assert!(!mission_title(lang, ENDLESS_START + 3).is_empty());
            assert!(!status_line(lang, 0).is_empty());
            assert!(!status_line(lang, ENDLESS_START).is_empty());
        }
    }
}
