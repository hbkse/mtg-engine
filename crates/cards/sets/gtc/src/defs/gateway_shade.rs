use crate::helpers::*;
use crate::ids::GATEWAY_SHADE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Gateway Shade: {B}: This creature gets +1/+1 until end of turn.
// Tap an untapped Gate you control: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GATEWAY_SHADE, "Gateway Shade", "{2}{B}", &["Shade"], 1, 1)
        .with_ability(
            Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
                .with_text("{B}: This creature gets +1/+1 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(
                    ObjectFilter::permanent()
                        .subtype("Gate")
                        .you_control()
                        .tapped(false),
                    1,
                )],
                vec![],
                Effect::pump_self(2, 2),
            )
            .with_text(
                "Tap an untapped Gate you control: This creature gets +2/+2 until end of turn.",
            ),
        )
}
