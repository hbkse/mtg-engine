use crate::helpers::*;
use crate::ids::VAMPIRE_GOURMAND;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Vampire Gourmand: Whenever this creature attacks, you may sacrifice another creature. If you do, draw a card and this creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_GOURMAND,
        "Vampire Gourmand",
        "{1}{B}",
        &["Vampire"],
        2,
        2,
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: creatures_you_control().other(),
            },
            then: Some(Box::new(Effect::seq(vec![
                Effect::draw(1),
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]))),
            otherwise: None,
        })
        .with_text("Whenever this creature attacks, you may sacrifice another creature. If you do, draw a card and this creature can't be blocked this turn."),
    )
}
