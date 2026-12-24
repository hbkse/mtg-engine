use crate::helpers::*;
use crate::ids::OSSUARY_RATS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ossuary Rats: When this creature enters, it deals X damage to target creature or planeswalker an opponent controls, where X is the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OSSUARY_RATS, "Ossuary Rats", "{5}{B}", &["Rat"], 3, 2)
        .with_ability(Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_or_planeswalker().opponent_controls())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(creature_card_in_your_graveyard()),
            },
        ).with_text("When this creature enters, it deals X damage to target creature or planeswalker an opponent controls, where X is the number of creature cards in your graveyard."))
}
