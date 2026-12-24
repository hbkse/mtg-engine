use crate::helpers::*;
use crate::ids::SPRY_AND_MIGHTY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};

// Spry and Mighty: Choose exactly two creatures you control. You draw X cards and the chosen creatures get +X/+X and gain trample until end of turn, where X is the difference between the chosen creatures' powers.
pub fn card() -> CardDefinition {
    let over_chosen = |what| Amount::Aggregate {
        over: Objects::named("chosen"),
        what,
    };
    CardDefinition::sorcery(SPRY_AND_MIGHTY, "Spry and Mighty", "{4}{G}").spell(
        vec![],
        // Without two creatures to choose, the spell does nothing.
        Effect::when(
            Condition::AmountAtLeast {
                amount: count(creatures_you_control()),
                n: 2,
            },
            Effect::seq(vec![
                Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 2)
                    .named("chosen"),
                // The difference of two powers: twice the greater minus their sum.
                Effect::SetX(Amount::Minus(
                    Box::new(Amount::Scaled(
                        Box::new(over_chosen(Aggregate::GreatestPower)),
                        2,
                    )),
                    Box::new(over_chosen(Aggregate::TotalPower)),
                )),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::X,
                },
                Effect::Pump {
                    what: Objects::named("chosen"),
                    power: Amount::X,
                    toughness: Amount::X,
                },
                Effect::gain_keyword(Objects::named("chosen"), Keyword::Trample),
            ]),
        ),
    )
}
