use crate::ids::GOBLIN_JAVELINEER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Javelineer: Haste
// Whenever this creature becomes blocked, it deals 1 damage to target creature blocking it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_JAVELINEER, "Goblin Javelineer", "{R}", &["Goblin", "Warrior"], 1, 1)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    by: None,
                },
                vec![TargetSpec::object(
                    ObjectFilter::creature().blocking(ObjectFilter::attached_self()),
                )],
                Effect::damage(1, 0),
            )
            .with_text("Whenever this creature becomes blocked, it deals 1 damage to target creature blocking it."),
        )
}
