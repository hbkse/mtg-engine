use crate::helpers::*;
use crate::ids::SELFLESS_SAVIOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Selfless Savior: Sacrifice this creature: Another target creature you control gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SELFLESS_SAVIOR, "Selfless Savior", "{W}", &["Dog"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        )
        .with_text("Sacrifice this creature: Another target creature you control gains indestructible until end of turn."),
    )
}
