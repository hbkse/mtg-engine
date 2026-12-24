use crate::ids::FIRE_SAGES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;

// Fire Sages: Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
// {1}{R}{R}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_SAGES,
        "Fire Sages",
        "{1}{R}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::firebending(1))
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(
                ManaCost::parse("{1}{R}{R}").expect("a mana cost"),
            )],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("{1}{R}{R}: Put a +1/+1 counter on this creature."),
    )
}
