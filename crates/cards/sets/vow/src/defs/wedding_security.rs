use crate::helpers::*;
use crate::ids::WEDDING_SECURITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Wedding Security: Whenever this creature attacks, you may sacrifice a Blood token. If you do, put a +1/+1 counter on this creature and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEDDING_SECURITY,
        "Wedding Security",
        "{3}{B}{B}",
        &["Vampire", "Soldier"],
        4,
        4,
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: blood_tokens_you_control(),
            },
            then: Some(Box::new(Effect::seq(vec![
                plus_one(Objects::This, 1),
                Effect::draw(1),
            ]))),
            otherwise: None,
        })
        .with_text("Whenever this creature attacks, you may sacrifice a Blood token. If you do, put a +1/+1 counter on this creature and draw a card."),
    )
}
