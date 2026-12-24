use crate::ids::SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Smaug, the Great Calamity: Flying
// // Spew Flame: Spew Flame deals 5 damage to target creature. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME,
        "Smaug, the Great Calamity",
        "{5}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_adventure(
        CardDefinition::sorcery(SMAUG_THE_GREAT_CALAMITY_SPEW_FLAME, "Spew Flame", "{4}{R}")
            .with_subtypes(&["Adventure"])
            .spell(vec![TargetSpec::creature()], Effect::damage(5, 0)),
    )
}
