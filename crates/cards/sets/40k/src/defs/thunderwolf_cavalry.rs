use crate::helpers::*;
use crate::ids::THUNDERWOLF_CAVALRY;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;

// Thunderwolf Cavalry: First strike
// Crushing Teeth — Whenever this creature deals combat damage to a player, put a +1/+1 counter on each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERWOLF_CAVALRY,
        "Thunderwolf Cavalry",
        "{4}{W}",
        &["Astartes", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            put_counters(
                Objects::Matching(creatures_you_control().other()),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        )
        .with_text("Crushing Teeth — Whenever this creature deals combat damage to a player, put a +1/+1 counter on each other creature you control."),
    )
}
