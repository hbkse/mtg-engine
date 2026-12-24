use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// "A 2/2 red Soldier creature token with firebending 1" (rule 702.189),
/// with the token's own reminder text.
pub fn token() -> CardDefinition {
    creature("Soldier", &[Color::Red], &["Soldier"], 2, 2).with_ability(
        Ability::firebending(1).with_text(
            "Firebending 1 (Whenever this token attacks, add {R}. This mana lasts until end of combat.)",
        ),
    )
}
