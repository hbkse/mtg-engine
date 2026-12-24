use crate::helpers::*;
use crate::ids::KRAVENS_CATS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kraven's Cats: {2}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAVENS_CATS,
        "Kraven's Cats",
        "{1}{G}",
        &["Cat", "Villain"],
        2,
        2,
    )
    .with_ability(
        Ability::activated_once_per_turn(vec![mana("{2}{G}")], vec![], Effect::pump_self(2, 2))
            .with_text(
                "{2}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.",
            ),
    )
}
