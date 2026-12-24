use crate::ids::MOGG_BOMBERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mogg Bombers: When another creature enters, sacrifice this creature and it deals 3 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOGG_BOMBERS, "Mogg Bombers", "{3}{R}", &["Goblin"], 3, 4)
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::creature().other()),
                vec![TargetSpec::player_or_planeswalker()],
                Effect::seq(vec![Effect::sacrifice(Objects::This), Effect::damage(3, 0)]),
            )
            .with_text("When another creature enters, sacrifice this creature and it deals 3 damage to target player or planeswalker."),
        )
}
