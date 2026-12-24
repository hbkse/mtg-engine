use crate::ids::SATORU_UMEZAWA;
use mtg_engine_core::ability::{Ability, ActivatedKeyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Satoru Umezawa: Whenever you activate a ninjutsu ability, look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order. This ability triggers only once each turn.
// Each creature card in your hand has ninjutsu {2}{U}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SATORU_UMEZAWA,
        "Satoru Umezawa",
        "{1}{U}{B}",
        &["Human", "Ninja"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Rules 602.2b / 702.49a: activating a ninjutsu ability.
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::KeywordAbility(ActivatedKeyword::Ninjutsu)),
            ),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
        .triggers_only_once_each_turn()
        .with_text("Whenever you activate a ninjutsu ability, look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order. This ability triggers only once each turn."),
    )
    // Rule 702.49a: ninjutsu functions from the hand.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::card_in_hand()
            .you_own()
            .with_type(CardType::Creature),
        ability: Box::new(Ability::ninjutsu("{2}{U}{B}")),
    }))
}
