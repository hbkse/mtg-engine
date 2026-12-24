use crate::ids::CURSE_OF_THE_NIGHTLY_HUNT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Curse of the Nightly Hunt: Enchant player
// Creatures enchanted player controls attack each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_THE_NIGHTLY_HUNT,
        "Curse of the Nightly Hunt",
        "{2}{R}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature().controlled_by_enchanted_player(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
