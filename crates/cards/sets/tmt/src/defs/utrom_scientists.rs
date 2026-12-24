use crate::helpers::*;
use crate::ids::UTROM_SCIENTISTS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Utrom Scientists: When this creature enters, tap up to one target creature and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UTROM_SCIENTISTS,
        "Utrom Scientists",
        "{2}{U}",
        &["Utrom", "Robot", "Scientist"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional()],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("When this creature enters, tap up to one target creature and put a stun counter on it."),
    )
}
