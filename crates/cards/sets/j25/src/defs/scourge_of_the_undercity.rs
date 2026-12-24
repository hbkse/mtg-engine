use crate::helpers::*;
use crate::ids::SCOURGE_OF_THE_UNDERCITY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Scourge of the Undercity: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// When this creature enters, another target creature you control gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCOURGE_OF_THE_UNDERCITY,
        "Scourge of the Undercity",
        "{1}{B}",
        &["Gorgon", "Vampire"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
        )
        .with_text("When this creature enters, another target creature you control gains lifelink until end of turn."),
    )
}
