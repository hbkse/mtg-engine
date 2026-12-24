use crate::helpers::*;
use crate::ids::WARFIRE_JAVELINEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Warfire Javelineer: When this creature enters, it deals X damage to target creature an opponent controls, where X is the number of instant and sorcery cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARFIRE_JAVELINEER, "Warfire Javelineer", "{3}{R}", &["Minotaur", "Warrior"], 2, 3).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(instant_or_sorcery_in_your_graveyard()),
            },
        )
        .with_text("When this creature enters, it deals X damage to target creature an opponent controls, where X is the number of instant and sorcery cards in your graveyard."),
    )
}
