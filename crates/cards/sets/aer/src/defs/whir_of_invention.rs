use crate::ids::WHIR_OF_INVENTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Whir of Invention: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Search your library for an artifact card with mana value X or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WHIR_OF_INVENTION, "Whir of Invention", "{X}{U}{U}{U}")
        .with_ability(Ability::improvise())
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
