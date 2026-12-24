use crate::helpers::*;
use crate::ids::THE_MOTHERLODE_EXCAVATOR;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// The Motherlode, Excavator: When The Motherlode enters, choose target opponent. You get an amount of {E} (energy counters) equal to the number of nonbasic lands that player controls.
// Whenever The Motherlode attacks, you may pay {E}{E}{E}{E}. When you do, destroy target nonbasic land defending player controls, and creatures that player controls without flying can't block this turn.
pub fn card() -> CardDefinition {
    let nonbasic_land = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .not_supertype(Supertype::Basic)
    };
    CardDefinition::creature(THE_MOTHERLODE_EXCAVATOR, "The Motherlode, Excavator", "{3}{R}{R}", &["Robot"], 5, 5)
        .also_type(CardType::Artifact)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::energy(
                    PlayerRef::Controller,
                    count(nonbasic_land().controlled_by(ControllerFilter::TargetPlayer(0))),
                ),
            )
            .with_text("When The Motherlode enters, choose target opponent. You get an amount of {E} (energy counters) equal to the number of nonbasic lands that player controls."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy { amount: Amount::Fixed(4) },
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            nonbasic_land().controlled_by(ControllerFilter::DefendingPlayer),
                        )],
                        effect: Box::new(Effect::seq(vec![
                            Effect::Destroy(Objects::Target(0)),
                            // Rule 611.2c: a rule for the turn about that
                            // player's creatures, so it covers those that
                            // arrive or lose flying later.
                            Effect::GrantPlayerAbilities {
                                player: PlayerRef::DefendingPlayer,
                                abilities: vec![Ability::Static(StaticAbility::Restriction {
                                    filter: creatures_you_control()
                                        .without_keyword(Keyword::Flying),
                                    restriction: Restriction::CantBlock,
                                })],
                                about: None,
                            },
                        ])),
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever The Motherlode attacks, you may pay {E}{E}{E}{E}. When you do, destroy target nonbasic land defending player controls, and creatures that player controls without flying can't block this turn."),
        )
}
