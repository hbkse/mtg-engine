use crate::helpers::*;
use crate::ids::RAPHAEL_MOST_ATTITUDE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};

// Raphael, Most Attitude: Menace (This creature can't be blocked except by two or more creatures.)
// Alliance — Whenever another creature you control enters, you may exile the top card of your library.
// Whenever Raphael attacks, until end of turn, you may play a card exiled with Raphael.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAPHAEL_MOST_ATTITUDE,
        "Raphael, Most Attitude",
        "{3}{R}",
        &["Mutant", "Ninja", "Turtle"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ExileWithSource(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                })),
            },
        )
        .with_text("Alliance — Whenever another creature you control enters, you may exile the top card of your library."),
    )
    .with_ability(
        // Rules 601.3 / 607.2a: any one of them, chosen as it's played; the
        // permission outlasts Raphael.
        Ability::when_attacks(Effect::MayPlay {
            what: Objects::ExiledWithThis,
            choose: None,
            until: PlayUntil::EndOfTurn,
            free: false,
            cast_only: false,
            terms: PlayTerms {
                up_to: Some(1),
                ..PlayTerms::default()
            },
        })
        .with_text("Whenever Raphael attacks, until end of turn, you may play a card exiled with Raphael."),
    )
}
