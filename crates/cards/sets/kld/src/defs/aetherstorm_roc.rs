use crate::helpers::*;
use crate::ids::AETHERSTORM_ROC;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Aetherstorm Roc: Flying
// Whenever this creature or another creature you control enters, you get {E} (an energy counter).
// Whenever this creature attacks, you may pay {E}{E}. If you do, put a +1/+1 counter on it and tap up to one target creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AETHERSTORM_ROC, "Aetherstorm Roc", "{2}{W}{W}", &["Bird"], 3, 3)
        .with_keywords(&[Flying])
        .with_ability(
            // "This creature or another creature you control" is every
            // creature you control.
            Ability::triggered(
                Trigger::enters(this_or(creatures_you_control())),
                vec![],
                Effect::energy(PlayerRef::Controller, 1),
            )
            .with_text("Whenever this creature or another creature you control enters, you get {E} (an energy counter)."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                )
                .optional()],
                // Rules 107.14 / 118.12: paid at most once.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy {
                        amount: Amount::Fixed(2),
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        plus_one_counter(Objects::This),
                        Effect::Tap(Objects::Target(0)),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("Whenever this creature attacks, you may pay {E}{E}. If you do, put a +1/+1 counter on it and tap up to one target creature defending player controls."),
        )
}
