use crate::ids::BATTLE_SCARRED_GOBLIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect};
use mtg_engine_core::target::ObjectFilter;

// Battle-Scarred Goblin: Whenever this creature becomes blocked, it deals 1 damage to each creature blocking it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BATTLE_SCARRED_GOBLIN, "Battle-Scarred Goblin", "{1}{R}", &["Goblin", "Warrior"], 2, 2).with_ability(
    Ability::triggered(
        Trigger::BecomesBlocked {
            what: ObjectFilter::attached_self(),
            each_creature: false,
            by: None,
        },
        vec![],
        Effect::damage(
            1,
            DamageTo::Each(ObjectFilter::creature().blocking(ObjectFilter::attached_self())),
        ),
    )
    .with_text("Whenever this creature becomes blocked, it deals 1 damage to each creature blocking it."),
)
}
