use crate::helpers::*;
use crate::ids::DEVOTEE_OF_STRENGTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Devotee of Strength: {4}{G}: Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOTEE_OF_STRENGTH,
        "Devotee of Strength",
        "{2}{G}",
        &["Snake", "Wizard"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}")],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 2),
        )
        .with_text("{4}{G}: Target creature gets +2/+2 until end of turn."),
    )
}
