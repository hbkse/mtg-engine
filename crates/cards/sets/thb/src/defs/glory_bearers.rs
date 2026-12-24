use crate::helpers::*;
use crate::ids::GLORY_BEARERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Glory Bearers: Whenever another creature you control attacks, it gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLORY_BEARERS,
        "Glory Bearers",
        "{3}{W}",
        &["Human", "Cleric"],
        3,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().other()),
            vec![],
            Effect::pump(Objects::Triggering, 0, 1),
        )
        .with_text(
            "Whenever another creature you control attacks, it gets +0/+1 until end of turn.",
        ),
    )
}
