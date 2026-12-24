use crate::helpers::*;
use crate::ids::SUMMON_CHOCO_MOG;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;

// Summon: Choco/Mog: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II, III, IV — Stampede! — Other creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(SUMMON_CHOCO_MOG, "Summon: Choco/Mog", "{2}{W}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Bird", "Moogle"])
        .with_pt(3, 3)
        .with_ability(
            Ability::chapter(
                &[1, 2, 3, 4],
                vec![],
                pump_all(creatures_you_control().other(), Amount::Fixed(1)),
            )
            .with_text("I, II, III, IV — Stampede! — Other creatures you control get +1/+0 until end of turn."),
        )
}
