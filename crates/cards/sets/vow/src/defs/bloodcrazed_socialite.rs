use crate::helpers::*;
use crate::ids::BLOODCRAZED_SOCIALITE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};

// Bloodcrazed Socialite: Menace
// When this creature enters, create a Blood token.
// Whenever this creature attacks, you may sacrifice a Blood token. If you do, it gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODCRAZED_SOCIALITE,
        "Bloodcrazed Socialite",
        "{3}{B}",
        &["Vampire"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_enters(create_blood(Amount::Fixed(1)))
            .with_text("When this creature enters, create a Blood token."),
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: blood_tokens_you_control(),
            },
            then: Some(Box::new(Effect::pump_self(2, 2))),
            otherwise: None,
        })
        .with_text("Whenever this creature attacks, you may sacrifice a Blood token. If you do, it gets +2/+2 until end of turn."),
    )
}
