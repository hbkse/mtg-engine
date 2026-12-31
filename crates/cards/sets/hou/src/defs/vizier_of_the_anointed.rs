use crate::ids::VIZIER_OF_THE_ANOINTED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;
// When this creature enters, you may search your library for a creature card with eternalize or embalm, put that card into your graveyard, then shuffle.
// Whenever you activate an eternalize or embalm ability, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIZIER_OF_THE_ANOINTED,
        "Vizier of the Anointed",
        "{3}{U}",
        &["Human", "Cleric"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Optional { effect: Box::new(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .any_of(vec![
                        ObjectFilter::card_in_library()
                            .with_keyword_ability(KeywordAbility::Eternalize, true),
                        ObjectFilter::card_in_library()
                            .with_keyword_ability(KeywordAbility::Embalm, true),
                    ]),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Graveyard,
            }) },
        )
        .with_text("When this creature enters, you may search your library for a creature card with eternalize or embalm, put that card into your graveyard, then shuffle."),
    )
    // Rules 602.2 / 702.128a / 702.129a: activating either keyword's
    // ability.
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::You)
                        .with(EventPredicate::KeywordAbility(ActivatedKeyword::Eternalize)),
                ),
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::You)
                        .with(EventPredicate::KeywordAbility(ActivatedKeyword::Embalm)),
                ),
            ]),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you activate an eternalize or embalm ability, draw a card."),
    )
}
