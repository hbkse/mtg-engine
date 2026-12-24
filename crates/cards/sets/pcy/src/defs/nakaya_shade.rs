use crate::helpers::*;
use crate::ids::NAKAYA_SHADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nakaya Shade: {B}: This creature gets +1/+1 until end of turn unless any player pays {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NAKAYA_SHADE, "Nakaya Shade", "{1}{B}", &["Shade"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            unless_any_player_pays(cost("{2}"), Effect::pump_self(1, 1)),
        )
        .with_text("{B}: This creature gets +1/+1 until end of turn unless any player pays {2}."),
    )
}
