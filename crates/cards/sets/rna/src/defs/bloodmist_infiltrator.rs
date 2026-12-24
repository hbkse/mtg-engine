use crate::helpers::*;
use crate::ids::BLOODMIST_INFILTRATOR;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Bloodmist Infiltrator: Whenever this creature attacks, you may sacrifice another creature. If you do, this creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODMIST_INFILTRATOR,
        "Bloodmist Infiltrator",
        "{2}{B}",
        &["Vampire"],
        3,
        1,
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: creatures_you_control().other(),
            },
            then: Some(Box::new(Effect::restrict(
                Objects::This,
                Restriction::CantBeBlocked,
            ))),
            otherwise: None,
        })
        .with_text("Whenever this creature attacks, you may sacrifice another creature. If you do, this creature can't be blocked this turn."),
    )
}
