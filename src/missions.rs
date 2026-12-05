//! Цепочка миссий и бесконечный режим фарма.
//!
//! Прогресс кодируется одним числом `stage` (как в сохранениях V1):
//! 0..=2 — первая миссия (по точкам), 3..=5 — вторая, 6 и дальше —
//! бесконечные контракты тройками точек. Старые сохранения с `stage` 0..=2
//! читаются как первая миссия — миграция не требуется.

use bevy::prelude::*;

use crate::i18n::Message;

pub const CHAIN_MISSIONS: usize = 5;
pub const WAYPOINT_BONUS: u32 = 100;

pub struct MissionDef {
    pub name: Message,
    pub brief: Message,
    pub waypoints: Vec<Vec3>,
    pub reward: u32,
    pub time_limit: f32,
    /// Принудительный уровень розыска на время миссии (погоня).
    pub forced_wanted: Option<u8>,
    /// Враждебные бандиты, которых нужно зачистить.
    pub bandits: usize,
}

fn mission_one() -> MissionDef {
    MissionDef {
        name: Message::MissionDeliveryName,
        brief: Message::MissionDeliveryBrief,
        waypoints: vec![
            Vec3::new(48.0, 1.3, -48.0),
            Vec3::new(-48.0, 1.3, -96.0),
            Vec3::new(96.0, 1.3, -144.0),
        ],
        reward: 450,
        time_limit: 180.0,
        forced_wanted: None,
        bandits: 0,
    }
}

fn mission_two() -> MissionDef {
    MissionDef {
        name: Message::MissionNightName,
        brief: Message::MissionNightBrief,
        waypoints: vec![
            Vec3::new(-192.0, 1.3, -96.0),
            Vec3::new(-192.0, 1.3, 192.0),
            Vec3::new(192.0, 1.3, 192.0),
        ],
        reward: 650,
        time_limit: 115.0,
        forced_wanted: None,
        bandits: 0,
    }
}

fn mission_three() -> MissionDef {
    MissionDef {
        name: Message::MissionHeistName,
        brief: Message::MissionHeistBrief,
        waypoints: vec![
            Vec3::new(288.0, 1.3, -48.0),
            Vec3::new(288.0, 1.3, -288.0),
            Vec3::new(-48.0, 1.3, -288.0),
        ],
        reward: 900,
        time_limit: 170.0,
        forced_wanted: Some(3),
        bandits: 0,
    }
}

fn mission_four() -> MissionDef {
    MissionDef {
        name: Message::MissionRaidName,
        brief: Message::MissionRaidBrief,
        waypoints: vec![Vec3::new(-288.0, 1.3, 24.0)],
        reward: 1100,
        time_limit: 220.0,
        forced_wanted: None,
        bandits: 4,
    }
}

fn mission_five() -> MissionDef {
    MissionDef {
        name: Message::MissionFinaleName,
        brief: Message::MissionFinaleBrief,
        waypoints: vec![
            Vec3::new(-288.0, 1.3, -288.0),
            Vec3::new(0.0, 1.3, -192.0),
            Vec3::new(288.0, 1.3, 0.0),
            Vec3::new(-96.0, 1.3, 288.0),
            Vec3::new(288.0, 1.3, -288.0),
        ],
        reward: 2500,
        time_limit: 320.0,
        forced_wanted: Some(4),
        bandits: 3,
    }
}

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
        2 => mission_three(),
        3 => mission_four(),
        4 => mission_five(),
        _ => contract_def(index - CHAIN_MISSIONS),
    }
}

/// Номера контрактов чередуют опорные точки, чтобы каждый маршрут был новым.
pub fn contract_def(index: usize) -> MissionDef {
    let stride = 3 + index % 3;
    let waypoints: Vec<Vec3> = (0..3)
        .map(|point| {
            CONTRACT_POOL[(index * stride + point * (2 + index % 2)) % CONTRACT_POOL.len()]
        })
        .collect();
    MissionDef {
        name: Message::MissionContractName,
        brief: Message::MissionContractBrief,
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

/// Конец цепочки миссий (5 миссий: 3+3+3+1+5 точек) = начало бесконечного режима.
pub const ENDLESS_START: usize = 15;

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
    fn chain_walks_through_all_five_missions_then_enters_endless() {
        assert_eq!(stage_plan(0).mission_index, 0);
        assert_eq!(CHAIN_MISSIONS, 5);
        // Конец третьей миссии открывает четвёртую, а пятая — бесконечный режим.
        let raid_start = stage_for(3, 0);
        assert_eq!(stage_plan(raid_start).mission_index, 3);
        let finale_start = stage_for(4, 0);
        assert_eq!(stage_plan(finale_start).mission_index, 4);
        let (stage, reward, event) = advance_stage(stage_for(4, 4));
        assert_eq!(event, StageEvent::EndlessStarted);
        assert!(reward > 2000);
        assert!(stage_plan(stage).endless);
    }

    #[test]
    fn missions_are_varied_in_length_and_rewards_grow() {
        let lengths: Vec<_> = (0..CHAIN_MISSIONS)
            .map(|index| mission_def(index).waypoints.len())
            .collect();
        assert_eq!(lengths, vec![3, 3, 3, 1, 5]);
        assert!(mission_def(0).reward < mission_def(4).reward);
        assert_eq!(mission_def(3).bandits, 4);
        assert_eq!(mission_def(4).forced_wanted, Some(4));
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
        assert_eq!(current_target(stage_for(4, 4)), mission_five().waypoints[4]);
    }

    #[test]
    fn timer_expiry_restarts_only_the_current_mission() {
        assert_eq!(restart_stage(1), 0);
        assert_eq!(restart_stage(stage_for(4, 3)), stage_for(4, 0));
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
                assert!(point.x.abs() <= 384.0 && point.z.abs() <= 384.0);
            }
            assert!(def.time_limit > 0.0);
        }
    }

    #[test]
    fn stage_encoding_round_trips_through_the_save_integer() {
        for stage in [0, 2, 3, 8, 9, 14, 15, 21, 40] {
            let plan = stage_plan(stage);
            assert_eq!(stage_for(plan.mission_index, plan.waypoint), stage);
        }
    }

    #[test]
    fn mission_texts_exist_for_every_language() {
        for lang in crate::i18n::Language::ALL {
            for index in 0..CHAIN_MISSIONS + 2 {
                assert!(!mission_title(lang, stage_for(index, 0)).is_empty());
                assert!(!status_line(lang, stage_for(index, 0)).is_empty());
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
