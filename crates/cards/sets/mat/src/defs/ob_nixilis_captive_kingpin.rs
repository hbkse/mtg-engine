use crate::helpers::*;
use crate::ids::OB_NIXILIS_CAPTIVE_KINGPIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};
use mtg_engine_core::event::{EventFilter, EventPredicate};

// Ob Nixilis, Captive Kingpin: Flying, trample
// Whenever one or more opponents each lose exactly 1 life, put a +1/+1 counter on Ob Nixilis. Exile the top card of your library. Until your next end step, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OB_NIXILIS_CAPTIVE_KINGPIN,
        "Ob Nixilis, Captive Kingpin",
        "{2}{B}{R}",
        &["Demon"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for the losses that happen at the same time.
            Trigger::OneOrMore(
                EventFilter::life_lost(Who::Opponent)
                    .with(EventPredicate::AmountAtLeast(1))
                    .with(EventPredicate::AmountAtMost(1)),
            ),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                may_play_top(1, None, PlayUntil::YourNextEndStep),
            ]),
        )
        .with_text("Whenever one or more opponents each lose exactly 1 life, put a +1/+1 counter on Ob Nixilis. Exile the top card of your library. Until your next end step, you may play that card."),
    )
}
