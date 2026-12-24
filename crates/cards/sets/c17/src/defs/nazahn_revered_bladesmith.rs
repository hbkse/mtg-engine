use crate::helpers::*;
use crate::ids::NAZAHN_REVERED_BLADESMITH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nazahn, Revered Bladesmith: When Nazahn enters, search your library for an Equipment card and reveal it. If you reveal a card named Hammer of Nazahn this way, put it onto the battlefield. Otherwise, put that card into your hand. Then shuffle.
// Whenever an equipped creature you control attacks, you may tap target creature defending player controls.
pub fn card() -> CardDefinition {
    let to_battlefield = Effect::put_onto_battlefield(Objects::named("found"));
    CardDefinition::creature(
        NAZAHN_REVERED_BLADESMITH,
        "Nazahn, Revered Bladesmith",
        "{4}{G}{W}",
        &["Cat", "Artificer"],
        5,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // The card stays in the library, revealed, until it's put where
            // it goes (the search shuffles).
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Equipment"),
                1,
                CardDestination::Stay,
            )
            .named("found"),
            Effect::if_else(
                Condition::Matches {
                    what: Objects::named("found"),
                    filter: ObjectFilter::card_in_library().named("Hammer of Nazahn"),
                },
                to_battlefield,
                Effect::ReturnToHand(Objects::named("found")),
            ),
        ]))
        .with_text("When Nazahn enters, search your library for an Equipment card and reveal it. If you reveal a card named Hammer of Nazahn this way, put it onto the battlefield. Otherwise, put that card into your hand. Then shuffle."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().equipped(true)),
            // Two players: the defending player is the opponent (508.5),
            // whatever the creature attacks.
            vec![TargetSpec::creature().opponent_controls()],
            Effect::Optional {
                effect: Box::new(Effect::Tap(Objects::Target(0))),
            },
        )
        .with_text("Whenever an equipped creature you control attacks, you may tap target creature defending player controls."),
    )
}
