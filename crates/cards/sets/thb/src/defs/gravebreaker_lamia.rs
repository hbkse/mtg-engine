use crate::ids::GRAVEBREAKER_LAMIA;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gravebreaker Lamia: Lifelink
// When this creature enters, search your library for a card, put it into your graveyard, then shuffle.
// Spells you cast from your graveyard cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAVEBREAKER_LAMIA,
        "Gravebreaker Lamia",
        "{4}{B}",
        &["Snake", "Lamia"],
        4,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::when_enters(Effect::search_library(
            ObjectFilter::card_in_library(),
            1,
            CardDestination::Graveyard,
        ))
        .with_text("When this creature enters, search your library for a card, put it into your graveyard, then shuffle."),
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell()
            .cast_from(FilterZone::Graveyard)
            .you_own(),
        amount: 1,
        per: None,
    }))
}
