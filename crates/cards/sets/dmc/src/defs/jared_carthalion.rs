use crate::helpers::*;
use crate::ids::JARED_CARTHALION;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Jared Carthalion: +1: Create a 3/3 Kavu creature token with trample that's all colors.
// −3: Choose up to two target creatures. For each of them, put a number of +1/+1 counters on it equal to the number of colors it is.
// −6: Return target multicolored card from your graveyard to your hand. If that card was all colors, draw a card and create two Treasure tokens.
// Jared Carthalion can be your commander.
// "Can be your commander" (rule 903.3) is deck construction: nothing to play.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(JARED_CARTHALION, "Jared Carthalion", "{W}{U}{B}{R}{G}", "Jared", 5)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::create_tokens(token("dmc", token_ids::KAVU), 1),
            )
            .with_text("+1: Create a 3/3 Kavu creature token with trample that's all colors."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Quantity {
                        of: Objects::Affected,
                        what: Quantity::ColorCount,
                    },
                },
            )
            .with_text("−3: Choose up to two target creatures. For each of them, put a number of +1/+1 counters on it equal to the number of colors it is."),
        )
        .with_ability(
            Ability::loyalty(
                -6,
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .owned_by(ControllerFilter::You)
                        .multicolored(),
                )],
                Effect::seq(vec![
                    // "Was all colors": as it was in the graveyard.
                    Effect::call_amount("colors", Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ColorCount,
                    }),
                    Effect::ReturnToHand(Objects::Target(0)),
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::named("colors"),
                            n: 5,
                        },
                        Effect::seq(vec![
                            Effect::draw(1),
                            Effect::create_tokens(token("dmu", token_ids::TREASURE), 2),
                        ]),
                    ),
                ]),
            )
            .with_text("−6: Return target multicolored card from your graveyard to your hand. If that card was all colors, draw a card and create two Treasure tokens."),
        )
}
