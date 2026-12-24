use crate::ids::ANJE_FALKENRATH;
use mtg_engine_core::ability::{Ability, Cost, Keyword, KeywordAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Anje Falkenrath: Haste
// {T}, Discard a card: Draw a card.
// Whenever you discard a card, if it has madness, untap Anje Falkenrath.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANJE_FALKENRATH,
        "Anje Falkenrath",
        "{1}{B}{R}",
        &["Vampire"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(vec![Cost::Tap, Cost::DiscardCard], vec![], Effect::draw(1))
            .with_text("{T}, Discard a card: Draw a card."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::discards(Who::You),
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .with_keyword_ability(KeywordAbility::Madness, true),
            },
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you discard a card, if it has madness, untap Anje Falkenrath."),
    )
}
