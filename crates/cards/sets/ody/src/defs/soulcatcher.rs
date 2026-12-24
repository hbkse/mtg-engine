use crate::ids::SOULCATCHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Soulcatcher: Flying
// Whenever a creature with flying dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULCATCHER,
        "Soulcatcher",
        "{1}{W}",
        &["Bird", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().with_keyword(Keyword::Flying)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a creature with flying dies, put a +1/+1 counter on this creature."),
    )
}
