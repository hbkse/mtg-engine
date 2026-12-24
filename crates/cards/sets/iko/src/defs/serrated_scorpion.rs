use crate::helpers::*;
use crate::ids::SERRATED_SCORPION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::Effect;

// Serrated Scorpion: When this creature dies, it deals 2 damage to each opponent and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERRATED_SCORPION,
        "Serrated Scorpion",
        "{B}",
        &["Scorpion"],
        1,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::seq(vec![
            damage_each_opponent(2),
            Effect::gain_life(2),
        ]))
        .with_text(
            "When this creature dies, it deals 2 damage to each opponent and you gain 2 life.",
        ),
    )
}
