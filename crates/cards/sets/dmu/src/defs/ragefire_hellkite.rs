use crate::ids::RAGEFIRE_HELLKITE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Ragefire Hellkite: Flying
// Whenever this creature attacks, you may sacrifice another creature. If you do, this creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAGEFIRE_HELLKITE,
        "Ragefire Hellkite",
        "{4}{R}{R}",
        &["Dragon"],
        5,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::creature().you_control().other(),
            },
            then: Some(Box::new(Effect::gain_keyword(Objects::This, DoubleStrike))),
            otherwise: None,
        })
        .with_text("Whenever this creature attacks, you may sacrifice another creature. If you do, this creature gains double strike until end of turn."),
    )
}
