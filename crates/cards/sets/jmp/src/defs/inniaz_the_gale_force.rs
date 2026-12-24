use crate::helpers::*;
use crate::ids::INNIAZ_THE_GALE_FORCE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Inniaz, the Gale Force: Flying
// {2}{W/U}: Attacking creatures with flying get +1/+1 until end of turn. ({W/U} can be paid with either {W} or {U}.)
// Whenever three or more creatures you control with flying attack, each player gains control of a nonland permanent of your choice controlled by the player to their right.
pub fn card() -> CardDefinition {
    let choose = |filter: ObjectFilter| Effect::choose_objects(PlayerRef::Controller, filter, 1);
    let one = |name: &'static str| Condition::AmountAtLeast {
        amount: count(ObjectFilter::permanent().among(Objects::named(name))),
        n: 1,
    };
    CardDefinition::creature(INNIAZ_THE_GALE_FORCE, "Inniaz, the Gale Force", "{3}{U}{U}", &["Djinn"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W/U}")],
                vec![],
                Effect::Pump {
                    what: Objects::Matching(
                        ObjectFilter::creature().attacking().with_keyword(Keyword::Flying),
                    ),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
            )
            .with_text("{2}{W/U}: Attacking creatures with flying get +1/+1 until end of turn. ({W/U} can be paid with either {W} or {U}.)"),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attack_with(
                    Who::You,
                    ObjectFilter::creature().with_keyword(Keyword::Flying),
                    3,
                ),
                vec![],
                // With two players, each is on the other's right: they
                // exchange the two permanents, both chosen by you. If one of
                // them controls no nonland permanent, the other's changes
                // hands all the same.
                Effect::seq(vec![
                    choose(nonland_permanent().you_control()).named("given"),
                    choose(nonland_permanent().opponent_controls()).named("taken"),
                    Effect::if_else(
                        Condition::All(vec![one("given"), one("taken")]),
                        Effect::ExchangeControl {
                            a: Objects::named("given"),
                            b: Objects::named("taken"),
                        },
                        Effect::seq(vec![
                            Effect::GainControl {
                                what: Objects::named("given"),
                                player: PlayerRef::EachOpponent,
                                until_end_of_turn: false,
                            },
                            Effect::GainControl {
                                what: Objects::named("taken"),
                                player: PlayerRef::Controller,
                                until_end_of_turn: false,
                            },
                        ]),
                    ),
                ]),
            )
            .with_text("Whenever three or more creatures you control with flying attack, each player gains control of a nonland permanent of your choice controlled by the player to their right."),
        )
}
