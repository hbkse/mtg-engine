use crate::helpers::*;
use crate::ids::ARCHON_OF_REDEMPTION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Archon of Redemption: Flying
// Whenever this creature or another creature you control with flying enters, you may gain life equal to that creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHON_OF_REDEMPTION,
        "Archon of Redemption",
        "{3}{W}{W}",
        &["Archon"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // "This creature" with or without flying, or another creature you
        // control with flying.
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::enters(
                    creatures_you_control()
                        .with_keyword(Keyword::Flying)
                        .other(),
                ),
            ]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    },
                }),
            },
        )
        .with_text("Whenever this creature or another creature you control with flying enters, you may gain life equal to that creature's power."),
    )
}
