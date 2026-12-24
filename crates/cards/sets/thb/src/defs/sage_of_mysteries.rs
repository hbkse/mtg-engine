use crate::helpers::*;
use crate::ids::SAGE_OF_MYSTERIES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sage of Mysteries: Constellation — Whenever an enchantment you control enters, target player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGE_OF_MYSTERIES,
        "Sage of Mysteries",
        "{U}",
        &["Human", "Wizard"],
        0,
        2,
    )
    .with_ability(
        Ability::triggered(
            constellation(),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_text("Constellation — Whenever an enchantment you control enters, target player mills two cards."),
    )
}
