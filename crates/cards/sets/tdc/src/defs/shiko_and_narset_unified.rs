use crate::helpers::*;
use crate::ids::SHIKO_AND_NARSET_UNIFIED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate};

// Shiko and Narset, Unified: Flying, vigilance
// Flurry — Whenever you cast your second spell each turn, copy that spell if it targets a permanent or player, and you may choose new targets for the copy. If you don't copy a spell this way, draw a card.
pub fn card() -> CardDefinition {
    let that_spell = || ObjectFilter::spell().with(Predicate::Is(Objects::Triggering));
    let matches = |filter| Condition::Matches {
        what: Objects::Triggering,
        filter,
    };
    // What it targeted, once it has left the stack (rule 608.2h: a countered
    // spell is copied as it last existed).
    let it_targeted = || {
        EventFilter::new(EventKind::Targeted)
            .source(ObjectFilter::in_zone(FilterZone::Any).with(Predicate::Is(Objects::Triggering)))
    };
    let targets_permanent_or_player = Condition::Any(vec![
        matches(ObjectFilter::spell().targeting(ObjectFilter::permanent())),
        matches(ObjectFilter::spell().targeting_player(ControllerFilter::Any)),
        Condition::All(vec![
            Condition::Not(Box::new(one_exists(that_spell()))),
            Condition::Any(vec![
                Condition::happened_this_turn(it_targeted().object(ObjectFilter::permanent())),
                Condition::happened_this_turn(it_targeted().with(EventPredicate::TargetIsPlayer)),
            ]),
        ]),
    ]);
    CardDefinition::creature(
        SHIKO_AND_NARSET_UNIFIED,
        "Shiko and Narset, Unified",
        "{1}{U}{R}{W}",
        &["Human", "Spirit", "Dragon"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::seq(vec![
                Effect::when(
                    targets_permanent_or_player,
                    Effect::copy_spell(Objects::Triggering).named("copied"),
                ),
                // "If you don't copy a spell this way": also one that can't
                // be copied.
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("copied"),
                        n: 0,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("Flurry — Whenever you cast your second spell each turn, copy that spell if it targets a permanent or player, and you may choose new targets for the copy. If you don't copy a spell this way, draw a card."),
    )
}
