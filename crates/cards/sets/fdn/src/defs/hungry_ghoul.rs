use crate::ids::HUNGRY_GHOUL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Hungry Ghoul: {1}, Sacrifice another creature: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUNGRY_GHOUL, "Hungry Ghoul", "{1}{B}", &["Zombie"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Mana(ManaCost::parse("{1}").unwrap()),
                    Cost::SacrificeMatching(ObjectFilter::creature().you_control().other()),
                ],
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("{1}, Sacrifice another creature: Put a +1/+1 counter on this creature."),
        )
}
