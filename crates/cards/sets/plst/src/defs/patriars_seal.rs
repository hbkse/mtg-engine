use crate::helpers::*;
use crate::ids::PATRIARS_SEAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Patriar's Seal: {T}: Add one mana of any color.
// {1}, {T}: Untap target legendary creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PATRIARS_SEAL, "Patriar's Seal", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(
                    creatures_you_control().supertype(Supertype::Legendary),
                )],
                Effect::Untap(Objects::Target(0)),
            )
            .with_text("{1}, {T}: Untap target legendary creature you control."),
        )
}
