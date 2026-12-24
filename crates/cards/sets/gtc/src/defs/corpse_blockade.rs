use crate::helpers::*;
use crate::ids::CORPSE_BLOCKADE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Corpse Blockade: Defender
// Sacrifice another creature: This creature gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORPSE_BLOCKADE,
        "Corpse Blockade",
        "{2}{B}",
        &["Zombie"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(creatures_you_control().other())],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
        )
        .with_text("Sacrifice another creature: This creature gains deathtouch until end of turn."),
    )
}
