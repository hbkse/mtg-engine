use crate::ids::ALGAE_GHARIAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Algae Gharial: Shroud
// Whenever another creature dies, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALGAE_GHARIAL,
        "Algae Gharial",
        "{3}{G}",
        &["Crocodile"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Shroud])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::plus_one_counters_on_self(1)),
            },
        )
        .with_text("Whenever another creature dies, you may put a +1/+1 counter on this creature."),
    )
}
