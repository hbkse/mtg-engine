use crate::helpers::*;
use crate::ids::RESHAPE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Reshape: As an additional cost to cast this spell, sacrifice an artifact.
// Search your library for an artifact card with mana value X or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RESHAPE, "Reshape", "{X}{U}{U}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact().you_control(),
        )))
        .spell(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Artifact)
                    .max_mana_value_amount(Amount::X),
                1,
                CardDestination::Battlefield,
            ),
        )
}
