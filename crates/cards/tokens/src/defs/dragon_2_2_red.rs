use crate::helpers::mana;
use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

/// A 2/2 red Dragon creature token with flying and "{R}: This creature gets
/// +1/+0 until end of turn."
pub fn token() -> CardDefinition {
    creature("Dragon", &[Color::Red], &["Dragon"], 2, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
                .with_text("{R}: This creature gets +1/+0 until end of turn."),
        )
}
