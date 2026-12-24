use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// "A 4/4 red Dragon creature token with flying and firebending 4" (rule
/// 702.189), with the token's own reminder text.
pub fn token() -> CardDefinition {
    creature("Dragon", &[Color::Red], &["Dragon"], 4, 4)
        .with_keywords(&[Flying])
        .with_ability(Ability::firebending(4).with_text(
            "firebending 4 (Whenever this token attacks, add {R}{R}{R}{R} to your mana pool. This mana lasts until end of combat.)",
        ))
}
