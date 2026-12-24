use crate::helpers::*;
use crate::ids::JASON_BRIGHT_GLOWING_PROPHET;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jason Bright, Glowing Prophet: Whenever a Zombie or Mutant you control dies, if its power was different from its base power, draw a card.
// Come Fly With Me — {2}, Sacrifice a creature: Put a +1/+1 counter on target creature you control. It gains flying until end of turn.
pub fn card() -> CardDefinition {
    let its = |what: Quantity| {
        Box::new(Amount::Quantity {
            of: Objects::Triggering,
            what,
        })
    };
    CardDefinition::creature(JASON_BRIGHT_GLOWING_PROPHET, "Jason Bright, Glowing Prophet", "{2}{U}", &["Zombie", "Mutant", "Advisor"], 2, 3)
        .legendary()
        .with_ability(
            Ability::triggered_if(
                Trigger::dies(
                    ObjectFilter::permanent()
                        .subtype("Zombie")
                        .subtype("Mutant")
                        .you_control(),
                ),
                // Rules 603.10a / 208.4b: both as it last existed.
                Condition::Not(Box::new(Condition::AmountEquals {
                    amount: Amount::Minus(its(Quantity::Power), its(Quantity::BasePower)),
                    n: 0,
                })),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever a Zombie or Mutant you control dies, if its power was different from its base power, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::SacrificeMatching(creatures_you_control())],
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    plus_one_counter(Objects::Target(0)),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                ]),
            )
            .with_text("Come Fly With Me — {2}, Sacrifice a creature: Put a +1/+1 counter on target creature you control. It gains flying until end of turn."),
        )
}
