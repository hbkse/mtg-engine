use crate::ids::GOBLIN_SWINE_RIDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect};
use mtg_engine_core::target::ObjectFilter;

// Goblin Swine-Rider: Whenever this creature becomes blocked, it deals 2 damage to each attacking creature and each blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_SWINE_RIDER,
        "Goblin Swine-Rider",
        "{R}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::damage(2, DamageTo::Each(ObjectFilter::creature().in_combat())),
        )
        .with_text("Whenever this creature becomes blocked, it deals 2 damage to each attacking creature and each blocking creature."),
    )
}
