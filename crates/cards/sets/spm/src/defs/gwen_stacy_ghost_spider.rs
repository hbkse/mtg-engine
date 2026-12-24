use crate::helpers::*;
use crate::ids::GWEN_STACY_GHOST_SPIDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gwen Stacy: When Gwen Stacy enters, exile the top card of your library. You may play that card for as long as you control this creature.
// {2}{U}{R}{W}: Transform Gwen Stacy. Activate only as a sorcery.
// // Ghost-Spider: Flying, vigilance, haste
// Whenever you play a land from exile or cast a spell from exile, put a +1/+1 counter on Ghost-Spider.
// Remove two counters from Ghost-Spider: Exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GWEN_STACY_GHOST_SPIDER,
        "Gwen Stacy",
        "{1}{R}",
        &["Human", "Performer", "Hero"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            may_play_top(1, None, PlayUntil::WhileYouControlSource),
        )
        .with_text("When Gwen Stacy enters, exile the top card of your library. You may play that card for as long as you control this creature."),
    )
    .with_ability(transform_ability(
        "{2}{U}{R}{W}",
        "{2}{U}{R}{W}: Transform Gwen Stacy. Activate only as a sorcery.",
    ))
    .with_modal_back_face(
        CardDefinition::creature(
            GWEN_STACY_GHOST_SPIDER,
            "Ghost-Spider",
            "{2}{U}{R}{W}",
            &["Spider", "Human", "Hero"],
            4,
            4,
        )
        .legendary()
        .with_keywords(&[Flying, Vigilance, Haste])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::On(
                        EventFilter::new(EventKind::LandPlayed)
                            .by(Who::You)
                            .from(FilterZone::Exile),
                    ),
                    Trigger::you_cast(ObjectFilter::spell().cast_from(FilterZone::Exile)),
                ]),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Whenever you play a land from exile or cast a spell from exile, put a +1/+1 counter on Ghost-Spider."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::remove_counters_from(ObjectFilter::attached_self(), None, 2)],
                vec![],
                may_play_top(1, None, PlayUntil::EndOfTurn),
            )
            .with_text("Remove two counters from Ghost-Spider: Exile the top card of your library. You may play that card this turn."),
        ),
    )
}
