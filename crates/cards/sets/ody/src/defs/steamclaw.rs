use crate::helpers::*;
use crate::ids::STEAMCLAW;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Steamclaw: {3}, {T}: Exile target card from a graveyard.
// {1}, Sacrifice this artifact: Exile target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STEAMCLAW, "Steamclaw", "{2}")
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("{3}, {T}: Exile target card from a graveyard."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("{1}, Sacrifice this artifact: Exile target card from a graveyard."),
        )
}
