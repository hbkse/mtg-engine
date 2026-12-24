use crate::helpers::*;
use crate::ids::MATOC_LAVAMANCER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Matoc, Lavamancer: Whenever a source you control deals damage, if at least one permanent or player was dealt exactly 2 of that damage, exile the top card of your library. You may play it until the end of your next turn.
// {R}, {T}, Exile two cards from your graveyard: Matoc deals 2 damage to any other target.
pub fn card() -> CardDefinition {
    // Rules 118.3 / 602.2b: two costs, two different cards.
    let exile = || Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_own());
    CardDefinition::creature(
        MATOC_LAVAMANCER,
        "Matoc, Lavamancer",
        "{3}{R}",
        &["Human", "Barbarian", "Wizard"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        // Rule 603.4: what was dealt can't change before it resolves, so the
        // "if" is part of the event.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::SourceDealtDamage)
                    .source(ObjectFilter::in_zone(FilterZone::Any).you_control())
                    .with(EventPredicate::DealtExactly {
                        amount: 2,
                        player: None,
                    }),
            ),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
        )
        .with_text("Whenever a source you control deals damage, if at least one permanent or player was dealt exactly 2 of that damage, exile the top card of your library. You may play it until the end of your next turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap, exile(), exile()],
            vec![TargetSpec::any_other_target(ObjectFilter::attached_self())],
            Effect::damage(2, 0),
        )
        .with_text("{R}, {T}, Exile two cards from your graveyard: Matoc deals 2 damage to any other target."),
    )
}
