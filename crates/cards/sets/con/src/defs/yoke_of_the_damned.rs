use crate::ids::YOKE_OF_THE_DAMNED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Yoke of the Damned: Enchant creature
// When a creature dies, destroy enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        YOKE_OF_THE_DAMNED,
        "Yoke of the Damned",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::attached())),
        )
        .with_text("When a creature dies, destroy enchanted creature."),
    )
}
