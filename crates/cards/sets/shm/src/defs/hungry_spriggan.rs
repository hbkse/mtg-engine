use crate::ids::HUNGRY_SPRIGGAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hungry Spriggan: Trample
// Whenever this creature attacks, it gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNGRY_SPRIGGAN,
        "Hungry Spriggan",
        "{2}{G}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_attacks(Effect::pump_self(3, 3))
            .with_text("Whenever this creature attacks, it gets +3/+3 until end of turn."),
    )
}
