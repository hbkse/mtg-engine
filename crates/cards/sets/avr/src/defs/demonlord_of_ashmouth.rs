use crate::helpers::*;
use crate::ids::DEMONLORD_OF_ASHMOUTH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Demonlord of Ashmouth: Flying
// When this creature enters, exile it unless you sacrifice another creature.
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEMONLORD_OF_ASHMOUTH,
        "Demonlord of Ashmouth",
        "{2}{B}{B}",
        &["Demon"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: creatures_you_control().other(),
            },
            then: None,
            otherwise: Some(Box::new(Effect::exile(Objects::Matching(
                ObjectFilter::attached_self(),
            )))),
        })
        .with_text("When this creature enters, exile it unless you sacrifice another creature."),
    )
    .with_ability(Ability::undying())
}
