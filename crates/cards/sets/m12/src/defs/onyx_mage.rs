use crate::helpers::*;
use crate::ids::ONYX_MAGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Onyx Mage: {1}{B}: Target creature you control gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ONYX_MAGE, "Onyx Mage", "{1}{B}", &["Human", "Wizard"], 2, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}")],
                vec![TargetSpec::creature().you_control()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
            )
            .with_text("{1}{B}: Target creature you control gains deathtouch until end of turn."),
        )
}
