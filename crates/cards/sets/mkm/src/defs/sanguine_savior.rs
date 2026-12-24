use crate::helpers::*;
use crate::ids::SANGUINE_SAVIOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sanguine Savior: Flying, lifelink
// Disguise {W/B}{W/B} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature is turned face up, another target creature you control gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANGUINE_SAVIOR,
        "Sanguine Savior",
        "{1}{W}{B}",
        &["Vampire", "Cleric"],
        2,
        1,
    )
    .with_keywords(&[Flying, Lifelink])
    .with_ability(Ability::disguise("{W/B}{W/B}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::gain_keyword(Objects::Target(0), Lifelink),
        )
        .with_text("When this creature is turned face up, another target creature you control gains lifelink until end of turn."),
    )
}
