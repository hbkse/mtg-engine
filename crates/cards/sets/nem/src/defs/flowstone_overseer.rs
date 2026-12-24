use crate::helpers::*;
use crate::ids::FLOWSTONE_OVERSEER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Flowstone Overseer: {R}{R}: Target creature gets +1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOWSTONE_OVERSEER,
        "Flowstone Overseer",
        "{2}{R}{R}{R}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}{R}")],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, -1),
        )
        .with_text("{R}{R}: Target creature gets +1/-1 until end of turn."),
    )
}
