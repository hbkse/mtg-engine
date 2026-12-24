use crate::helpers::*;
use crate::ids::BASKING_ROOTWALLA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Basking Rootwalla: {1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
// Madness {0} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASKING_ROOTWALLA,
        "Basking Rootwalla",
        "{G}",
        &["Lizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{G}")], vec![], Effect::pump_self(2, 2))
            .activate_only_once_each_turn()
            .with_text(
                "{1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.",
            ),
    )
    .with_ability(Ability::madness("{0}"))
}
