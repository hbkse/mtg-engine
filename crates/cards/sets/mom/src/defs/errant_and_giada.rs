use crate::ids::ERRANT_AND_GIADA;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flash, Flying},
    StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Errant and Giada: Flash
// Flying
// You may look at the top card of your library any time.
// You may cast spells with flash or flying from the top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERRANT_AND_GIADA,
        "Errant and Giada",
        "{1}{W}{U}",
        &["Human", "Angel"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Flash, Flying])
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_own()
            .top_of_library()
            .any_of(vec![
                ObjectFilter::card_in_library().with_keyword(Flash),
                ObjectFilter::card_in_library().with_keyword(Flying),
            ]),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
