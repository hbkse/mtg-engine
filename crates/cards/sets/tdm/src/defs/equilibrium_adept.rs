use crate::helpers::*;
use crate::ids::EQUILIBRIUM_ADEPT;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};
use mtg_engine_core::target::ObjectFilter;

// Equilibrium Adept: When this creature enters, exile the top card of your library. Until the end of your next turn, you may play that card.
// Flurry — Whenever you cast your second spell each turn, this creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EQUILIBRIUM_ADEPT,
        "Equilibrium Adept",
        "{3}{R}",
        &["Dog", "Monk"],
        2,
        4,
    )
    .with_ability(
        Ability::when_enters(may_play_top(1, None, PlayUntil::EndOfYourNextTurn)).with_text(
            "When this creature enters, exile the top card of your library. Until the end of your next turn, you may play that card.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::gain_keyword(Objects::This, DoubleStrike),
        )
        .with_text("Flurry — Whenever you cast your second spell each turn, this creature gains double strike until end of turn."),
    )
}
