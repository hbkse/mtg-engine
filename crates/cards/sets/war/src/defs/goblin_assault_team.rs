use crate::helpers::*;
use crate::ids::GOBLIN_ASSAULT_TEAM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Goblin Assault Team: Haste
// When this creature dies, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_ASSAULT_TEAM,
        "Goblin Assault Team",
        "{3}{R}",
        &["Goblin", "Warrior"],
        4,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(creatures_you_control())],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("When this creature dies, put a +1/+1 counter on target creature you control."),
    )
}
