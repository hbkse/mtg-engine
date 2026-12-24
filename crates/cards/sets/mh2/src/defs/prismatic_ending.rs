use crate::helpers::*;
use crate::ids::PRISMATIC_ENDING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Prismatic Ending: Converge — Exile target nonland permanent if its mana value is less than or equal to the number of colors of mana spent to cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PRISMATIC_ENDING, "Prismatic Ending", "{X}{W}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::when(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::permanent().max_mana_value_amount(colors_spent()),
            },
            Effect::exile(Objects::Target(0)),
        ),
    )
}
