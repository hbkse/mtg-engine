use crate::helpers::*;
use crate::ids::KIRK_COMMANDING_OFFICER;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kirk, Commanding Officer: Whenever you attack while creatures you control have total power 8 or greater, exile the top card of your library. You may play that card this turn.
// {2}, Sacrifice Kirk: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KIRK_COMMANDING_OFFICER,
        "Kirk, Commanding Officer",
        "{1}{R}{W}",
        &["Human", "Officer"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::attack(Who::You, 1)),
                condition: Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control()),
                        what: Aggregate::TotalPower,
                    },
                    n: 8,
                },
            },
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms::default(),
                },
            ]),
        )
        .with_text("Whenever you attack while creatures you control have total power 8 or greater, exile the top card of your library. You may play that card this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{2}, Sacrifice Kirk: Destroy target artifact or enchantment."),
    )
}
