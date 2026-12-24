use crate::helpers::*;
use crate::ids::GHOST_LIT_NOURISHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ghost-Lit Nourisher: {2}{G}, {T}: Target creature gets +2/+2 until end of turn.
// Channel — {3}{G}, Discard this card: Target creature gets +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOST_LIT_NOURISHER,
        "Ghost-Lit Nourisher",
        "{2}{G}",
        &["Spirit"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 2),
        )
        .with_text("{2}{G}, {T}: Target creature gets +2/+2 until end of turn."),
    )
    .with_ability(channel(
        "{3}{G}",
        vec![TargetSpec::creature()],
        Effect::pump(0, 4, 4),
        "Channel — {3}{G}, Discard this card: Target creature gets +4/+4 until end of turn.",
    ))
}
