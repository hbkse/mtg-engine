use crate::helpers::*;
use crate::ids::BLAZING_ROOTWALLA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Blazing Rootwalla: {R}: This creature gets +2/+0 until end of turn. Activate only once each turn.
// Madness {0} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLAZING_ROOTWALLA,
        "Blazing Rootwalla",
        "{R}",
        &["Lizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated_once_per_turn(vec![mana("{R}")], vec![], Effect::pump_self(2, 0))
            .with_text(
                "{R}: This creature gets +2/+0 until end of turn. Activate only once each turn.",
            ),
    )
    .with_ability(Ability::madness("{0}"))
}
