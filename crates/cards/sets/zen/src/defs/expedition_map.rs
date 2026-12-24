use crate::ids::EXPEDITION_MAP;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Expedition Map: {2}, {T}, Sacrifice this artifact: Search your library for a land card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EXPEDITION_MAP, "Expedition Map", "{1}").with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{2}").unwrap()),
                Cost::Tap,
                Cost::SacrificeThis,
            ],
            vec![],
            Effect::search_library(ObjectFilter::card_in_library().with_type(Land), 1, CardDestination::Hand),
        ).with_text("{2}, {T}, Sacrifice this artifact: Search your library for a land card, reveal it, put it into your hand, then shuffle.")
    )
}
