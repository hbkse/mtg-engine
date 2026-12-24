use crate::helpers::*;
use crate::ids::BOLRAC_CLAN_CRUSHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Bolrac-Clan Crusher: {T}, Remove a +1/+1 counter from a creature you control: This creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOLRAC_CLAN_CRUSHER,
        "Bolrac-Clan Crusher",
        "{3}{R}{G}",
        &["Ogre", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::remove_counters_from(creatures_you_control(), CounterKind::PlusOnePlusOne, 1),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{T}, Remove a +1/+1 counter from a creature you control: This creature deals 2 damage to any target."),
    )
}
