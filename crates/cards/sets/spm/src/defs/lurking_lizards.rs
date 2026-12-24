use crate::ids::LURKING_LIZARDS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Lurking Lizards: Trample
// Whenever you cast a spell with mana value 4 or greater, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LURKING_LIZARDS,
        "Lurking Lizards",
        "{1}{G}",
        &["Lizard", "Villain"],
        1,
        3,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().min_mana_value(4)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you cast a spell with mana value 4 or greater, put a +1/+1 counter on this creature."),
    )
}
