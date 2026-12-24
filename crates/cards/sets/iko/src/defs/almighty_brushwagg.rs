use crate::helpers::*;
use crate::ids::ALMIGHTY_BRUSHWAGG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Almighty Brushwagg: Trample
// {3}{G}: This creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALMIGHTY_BRUSHWAGG,
        "Almighty Brushwagg",
        "{G}",
        &["Brushwagg"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::activated(vec![mana("{3}{G}")], vec![], Effect::pump_self(3, 3))
            .with_text("{3}{G}: This creature gets +3/+3 until end of turn."),
    )
}
