use crate::helpers::*;
use crate::ids::TETHERED_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tethered Griffin: Flying
// When you control no enchantments, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TETHERED_GRIFFIN,
        "Tethered Griffin",
        "{W}",
        &["Griffin"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 603.8: a state trigger.
    .with_ability(
        Ability::triggered(
            Trigger::State(Condition::Not(Box::new(one_exists(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            )))),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("When you control no enchantments, sacrifice this creature."),
    )
}
