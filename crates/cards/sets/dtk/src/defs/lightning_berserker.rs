use crate::helpers::*;
use crate::ids::LIGHTNING_BERSERKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Lightning Berserker: {R}: This creature gets +1/+0 until end of turn.
// Dash {R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTNING_BERSERKER,
        "Lightning Berserker",
        "{R}",
        &["Human", "Berserker"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
    .dash("{R}")
}
