use crate::helpers::*;
use crate::ids::DREADMALKIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dreadmalkin: Menace (This creature can't be blocked except by two or more creatures.)
// {2}{B}, Sacrifice another creature or planeswalker: Put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREADMALKIN, "Dreadmalkin", "{B}", &["Zombie", "Cat"], 1, 1)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}{B}"),
                    Cost::SacrificeMatching(creature_or_planeswalker().you_control().other()),
                ],
                vec![],
                Effect::plus_one_counters_on_self(2),
            )
            .with_text("{2}{B}, Sacrifice another creature or planeswalker: Put two +1/+1 counters on this creature."),
        )
}
