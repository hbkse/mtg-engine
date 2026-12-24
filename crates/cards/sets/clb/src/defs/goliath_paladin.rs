use crate::ids::GOLIATH_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Goliath Paladin: Vigilance
// When this creature enters, you take the initiative.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLIATH_PALADIN,
        "Goliath Paladin",
        "{4}{W}",
        &["Giant", "Knight"],
        3,
        6,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::take_the_initiative())
            .with_text("When this creature enters, you take the initiative."),
    )
}
