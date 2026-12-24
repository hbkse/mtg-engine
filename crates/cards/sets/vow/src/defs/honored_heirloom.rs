use crate::helpers::*;
use crate::ids::HONORED_HEIRLOOM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Honored Heirloom: {T}: Add one mana of any color.
// {2}, {T}: Exile target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HONORED_HEIRLOOM, "Honored Heirloom", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("{2}, {T}: Exile target card from a graveyard."),
        )
}
