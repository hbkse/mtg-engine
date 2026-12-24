use crate::ids::BLADE_BLIZZARD_KITSUNE;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike};
use mtg_engine_core::card::CardDefinition;

// Blade-Blizzard Kitsune: Ninjutsu {3}{W} ({3}{W}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Double strike
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADE_BLIZZARD_KITSUNE,
        "Blade-Blizzard Kitsune",
        "{2}{W}",
        &["Fox", "Ninja"],
        2,
        2,
    )
    .with_keywords(&[DoubleStrike])
    .with_ability(Ability::ninjutsu("{3}{W}"))
}
