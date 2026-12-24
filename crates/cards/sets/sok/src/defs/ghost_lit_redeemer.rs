use crate::helpers::*;
use crate::ids::GHOST_LIT_REDEEMER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ghost-Lit Redeemer: {W}, {T}: You gain 2 life.
// Channel — {1}{W}, Discard this card: You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOST_LIT_REDEEMER,
        "Ghost-Lit Redeemer",
        "{W}",
        &["Spirit"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{W}"), Cost::Tap], vec![], Effect::gain_life(2))
            .with_text("{W}, {T}: You gain 2 life."),
    )
    .with_ability(channel(
        "{1}{W}",
        vec![],
        Effect::gain_life(4),
        "Channel — {1}{W}, Discard this card: You gain 4 life.",
    ))
}
