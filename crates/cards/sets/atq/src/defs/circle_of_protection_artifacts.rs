use crate::helpers::*;
use crate::ids::CIRCLE_OF_PROTECTION_ARTIFACTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Circle of Protection: Artifacts: {2}: The next time an artifact source of your choice would deal damage to you this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CIRCLE_OF_PROTECTION_ARTIFACTS, "Circle of Protection: Artifacts", "{1}{W}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::prevent_next_from_chosen_source(ObjectFilter::permanent().with_type(Artifact), None),
            )
            .with_text("{2}: The next time an artifact source of your choice would deal damage to you this turn, prevent that damage."),
        )
}
