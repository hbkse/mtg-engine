use crate::ids::SOLTARI_TROOPER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Soltari Trooper: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Whenever this creature attacks, it gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLTARI_TROOPER,
        "Soltari Trooper",
        "{1}{W}",
        &["Soltari", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::pump_self(1, 1))
            .with_text("Whenever this creature attacks, it gets +1/+1 until end of turn."),
    )
}
