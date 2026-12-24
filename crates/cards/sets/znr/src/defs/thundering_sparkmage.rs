use crate::helpers::*;
use crate::ids::THUNDERING_SPARKMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thundering Sparkmage: When this creature enters, it deals X damage to target creature or planeswalker, where X is the number of creatures in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(THUNDERING_SPARKMAGE, "Thundering Sparkmage", "{3}{R}", &["Human", "Wizard"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creature_or_planeswalker())],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: party_size(),
                },
            )
            .with_text("When this creature enters, it deals X damage to target creature or planeswalker, where X is the number of creatures in your party."),
        )
}
