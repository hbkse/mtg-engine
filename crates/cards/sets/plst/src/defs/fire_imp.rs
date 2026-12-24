use crate::ids::FIRE_IMP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Fire Imp: When this creature enters, it deals 2 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIRE_IMP, "Fire Imp", "{2}{R}", &["Imp"], 2, 1).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::damage(2, 0),
        )
        .with_text("When this creature enters, it deals 2 damage to target creature."),
    )
}
