use crate::helpers::*;
use crate::ids::FIRE_NATION_SENTINELS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Fire Nation Sentinels: Whenever a nontoken creature an opponent controls dies, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_NATION_SENTINELS,
        "Fire Nation Sentinels",
        "{3}{B}{B}",
        &["Human", "Soldier"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().opponent_controls().token(false)),
            vec![],
            plus_one(Objects::Matching(creatures_you_control()), 1),
        )
        .with_text("Whenever a nontoken creature an opponent controls dies, put a +1/+1 counter on each creature you control."),
    )
}
