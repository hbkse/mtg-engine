use crate::ids::HOARDING_BROODLORD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Hoarding Broodlord: Convoke
// Flying
// When this creature enters, search your library for a card, exile it face down, then shuffle. For as long as that card remains exiled, you may play it.
// Spells you cast from exile have convoke.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOARDING_BROODLORD,
        "Hoarding Broodlord",
        "{5}{B}{B}{B}",
        &["Dragon"],
        7,
        6,
    )
    .with_keywords(&[Keyword::Convoke, Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::search_library(
                ObjectFilter::card_in_library(),
                1,
                CardDestination::ExileFaceDown,
            ).named("found"),
            Effect::MayPlay {
                what: Objects::named("found"),
                choose: None,
                until: PlayUntil::WhileExiled,
                free: false,
                cast_only: false,
                terms: PlayTerms::default(),
            },
        ]))
        .with_text("When this creature enters, search your library for a card, exile it face down, then shuffle. For as long as that card remains exiled, you may play it."),
    )
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().cast_from(FilterZone::Exile),
        ability: Box::new(Ability::Keyword(Keyword::Convoke)),
    }))
}
