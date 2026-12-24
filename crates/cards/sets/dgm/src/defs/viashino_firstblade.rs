use crate::ids::VIASHINO_FIRSTBLADE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Viashino Firstblade: Haste
// When this creature enters, it gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_FIRSTBLADE,
        "Viashino Firstblade",
        "{1}{R}{W}",
        &["Lizard", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::when_enters(Effect::pump_self(2, 2))
            .with_text("When this creature enters, it gets +2/+2 until end of turn."),
    )
}
