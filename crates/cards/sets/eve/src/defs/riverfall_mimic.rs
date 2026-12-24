use crate::ids::RIVERFALL_MIMIC;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Riverfall Mimic: Whenever you cast a spell that's both blue and red, this creature has base power and toughness 3/3 until end of turn and can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIVERFALL_MIMIC,
        "Riverfall Mimic",
        "{1}{U/R}",
        &["Shapeshifter"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .color(Color::Blue)
                    .with(Predicate::Color(vec![Color::Red])),
            ),
            vec![],
            Effect::seq(vec![
                Effect::set_base_power_toughness(
                    Objects::This,
                    Amount::Fixed(3),
                    Amount::Fixed(3),
                    true,
                ),
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]),
        )
        .with_text("Whenever you cast a spell that's both blue and red, this creature has base power and toughness 3/3 until end of turn and can't be blocked this turn."),
    )
}
