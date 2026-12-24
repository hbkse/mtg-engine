use crate::helpers::*;
use crate::ids::DRAGONHAWK_FATES_TEMPEST;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Dragonhawk, Fate's Tempest: Flying
// Whenever Dragonhawk enters or attacks, exile the top X cards of your library, where X is the number of creatures you control with power 4 or greater. You may play those cards until your next end step. At the beginning of your next end step, Dragonhawk deals 2 damage to each opponent for each of those cards that are still exiled.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONHAWK_FATES_TEMPEST,
        "Dragonhawk, Fate's Tempest",
        "{3}{R}{R}",
        &["Bird", "Dragon"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(count(creatures_you_control().min_power(4))),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::YourNextEndStep,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::step_begins(Step::End, Who::You))),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::EachOpponent),
                        amount: Amount::Scaled(
                            Box::new(Amount::Aggregate {
                                over: Objects::Matching(
                                    ObjectFilter::card_in_exile().among(Objects::named("exiled")),
                                ),
                                what: Aggregate::Count,
                            }),
                            2,
                        ),
                    },
                ),
            ]),
        )
        .with_text("Whenever Dragonhawk enters or attacks, exile the top X cards of your library, where X is the number of creatures you control with power 4 or greater. You may play those cards until your next end step. At the beginning of your next end step, Dragonhawk deals 2 damage to each opponent for each of those cards that are still exiled."),
    )
}
