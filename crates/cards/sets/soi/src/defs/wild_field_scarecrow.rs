use crate::helpers::*;
use crate::ids::WILD_FIELD_SCARECROW;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Wild-Field Scarecrow: Defender
// {2}, Sacrifice this creature: Search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILD_FIELD_SCARECROW,
        "Wild-Field Scarecrow",
        "{3}",
        &["Scarecrow"],
        1,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![],
            Effect::search_library(
                ObjectFilter::basic_land_card_in_library(),
                2,
                CardDestination::Hand,
            ),
        )
        .with_text("{2}, Sacrifice this creature: Search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle."),
    )
}
