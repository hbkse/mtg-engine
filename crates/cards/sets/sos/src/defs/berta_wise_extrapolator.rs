use crate::helpers::*;
use crate::ids::BERTA_WISE_EXTRAPOLATOR;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Berta, Wise Extrapolator: Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this creature's power or toughness, put a +1/+1 counter on this creature.)
// Whenever one or more +1/+1 counters are put on Berta, add one mana of any color.
// {X}, {T}: Create a 0/0 green and blue Fractal creature token and put X +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BERTA_WISE_EXTRAPOLATOR, "Berta, Wise Extrapolator", "{2}{G}{U}", &["Frog", "Druid"], 1, 4)
        .legendary()
        .with_ability(Ability::increment())
        .with_ability(
            Ability::triggered(
                Trigger::counters_put(ObjectFilter::attached_self(), CounterKind::PlusOnePlusOne, Who::Any),
                vec![],
                Effect::produce(ManaProduce::Choice {
                    options: Color::ALL.iter().map(|c| ManaType::from_color(*c)).collect(),
                    count: 1,
                }),
            )
            .with_text("Whenever one or more +1/+1 counters are put on Berta, add one mana of any color."),
        )
        .with_ability(
            Ability::activated(vec![mana("{X}"), Cost::Tap], vec![], fractal_with_counters(Amount::X))
                .with_text("{X}, {T}: Create a 0/0 green and blue Fractal creature token and put X +1/+1 counters on it."),
        )
}
