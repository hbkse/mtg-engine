use crate::ids::REALITY_ACID;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Reality Acid: Enchant permanent
// Vanishing 3 (This Aura enters with three time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// When this Aura leaves the battlefield, enchanted permanent's controller sacrifices it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(REALITY_ACID, "Reality Acid", "{2}{U}", ObjectFilter::permanent())
        .vanishing(Some(3))
        // Rule 603.10a: what it enchanted as it left.
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::its_controller_sacrifices(Objects::Attached),
            )
            .with_text("When this Aura leaves the battlefield, enchanted permanent's controller sacrifices it."),
        )
}
