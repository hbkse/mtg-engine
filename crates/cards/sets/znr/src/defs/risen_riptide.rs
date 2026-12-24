use crate::ids::RISEN_RIPTIDE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Risen Riptide: Whenever you cast a kicked spell, this creature has base power and toughness 5/5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RISEN_RIPTIDE, "Risen Riptide", "{2}{U}", &["Elemental"], 0, 5)
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().kicked()),
                vec![],
                Effect::set_base_power_toughness(
                    Objects::This,
                    Amount::Fixed(5),
                    Amount::Fixed(5),
                    true,
                ),
            )
            .with_text("Whenever you cast a kicked spell, this creature has base power and toughness 5/5 until end of turn."),
        )
}
