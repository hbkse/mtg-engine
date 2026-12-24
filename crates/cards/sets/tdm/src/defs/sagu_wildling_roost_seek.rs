use crate::ids::SAGU_WILDLING_ROOST_SEEK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Sagu Wildling: Flying
// When this creature enters, you gain 3 life.
// // Roost Seek: Search your library for a basic land card, reveal it, put it into your hand, then shuffle. (Also shuffle this card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGU_WILDLING_ROOST_SEEK,
        "Sagu Wildling",
        "{4}{G}",
        &["Dragon"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
    .with_omen(
        CardDefinition::sorcery(SAGU_WILDLING_ROOST_SEEK, "Roost Seek", "{G}")
            .with_subtypes(&["Omen"])
            .spell(
                vec![],
                Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::basic_land_card_in_library(),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                },
            ),
    )
}
