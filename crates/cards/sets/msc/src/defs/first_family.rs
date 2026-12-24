use crate::helpers::*;
use crate::ids::FIRST_FAMILY;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// First Family: You draw X cards and gain X life, where X is the number of colors among permanents you control and spells you've cast this turn.
pub fn card() -> CardDefinition {
    // The number of colors that a permanent you control is or a spell you've
    // cast this turn was (rule 105.1): one for each color found. This spell
    // is one you've cast (601.2i); a copy of it wasn't cast (707.10).
    let colors = [
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ]
    .into_iter()
    .map(|color| Amount::IfElse {
        condition: Box::new(Condition::Any(vec![
            control_at_least(ObjectFilter::permanent().color(color), 1),
            Condition::happened_this_turn(EventFilter::cast(
                Who::You,
                ObjectFilter::spell().color(color),
            )),
        ])),
        then: Box::new(Amount::Fixed(1)),
        otherwise: Box::new(Amount::Fixed(0)),
    })
    .reduce(|sum, one| {
        // a + b.
        Amount::Minus(Box::new(sum), Box::new(Amount::Scaled(Box::new(one), -1)))
    })
    .expect("five colors");
    CardDefinition::instant(FIRST_FAMILY, "First Family", "{2}{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            // One X for both (rule 608.2h).
            Effect::call_amount("colors", colors),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("colors"),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("colors"),
            },
        ]),
    )
}
