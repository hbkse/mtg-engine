use crate::helpers::*;
use crate::ids::STORMCLAW_RAGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Stormclaw Rager: {1}, Sacrifice another creature or artifact: Put a +1/+1 counter on this creature and draw a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMCLAW_RAGER,
        "Stormclaw Rager",
        "{1}{B}{R}",
        &["Ogre", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(artifact_or_creature().other().you_control()),
            ],
            vec![],
            Effect::seq(vec![plus_one_counter(Objects::This), Effect::draw(1)]),
        )
        .with_text("{1}, Sacrifice another creature or artifact: Put a +1/+1 counter on this creature and draw a card. Activate only as a sorcery."),
    )
}
