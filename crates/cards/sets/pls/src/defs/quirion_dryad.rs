use crate::ids::QUIRION_DRYAD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Quirion Dryad: Whenever you cast a spell that's white, blue, black, or red, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUIRION_DRYAD, "Quirion Dryad", "{1}{G}", &["Dryad"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(
                    ObjectFilter::spell()
                        .color(Color::White)
                        .color(Color::Blue)
                        .color(Color::Black)
                        .color(Color::Red),
                ),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Whenever you cast a spell that's white, blue, black, or red, put a +1/+1 counter on this creature."),
        )
}
