use crate::ids::DRAGONSTORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Dragonstorm: Search your library for a Dragon permanent card, put it onto the battlefield, then shuffle.
// Storm (When you cast this spell, copy it for each spell cast before it this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DRAGONSTORM, "Dragonstorm", "{8}{R}")
        .spell(
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .subtype("Dragon")
                    .with_type(CardType::Artifact)
                    .with_type(CardType::Creature)
                    .with_type(CardType::Enchantment)
                    .with_type(CardType::Land)
                    .with_type(CardType::Planeswalker)
                    .with_type(CardType::Battle),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_ability(Ability::storm())
}
