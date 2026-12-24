use crate::helpers::*;
use crate::ids::THISTLEDOWN_PLAYERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Thistledown Players: Whenever this creature attacks, untap target nonland permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THISTLEDOWN_PLAYERS,
        "Thistledown Players",
        "{2}{W}",
        &["Mouse", "Bard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(nonland_permanent())],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("Whenever this creature attacks, untap target nonland permanent."),
    )
}
