use crate::helpers::*;
use crate::ids::GOBBLING_OOZE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Gobbling Ooze: {G}, Sacrifice another creature: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBBLING_OOZE, "Gobbling Ooze", "{4}{G}", &["Ooze"], 3, 3)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{G}"),
                    Cost::SacrificeMatching(creatures_you_control().other()),
                ],
                vec![],
                plus_one_counter_on(Objects::This),
            )
            .with_text("{G}, Sacrifice another creature: Put a +1/+1 counter on this creature."),
        )
}
