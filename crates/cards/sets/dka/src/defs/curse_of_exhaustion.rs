use crate::ids::CURSE_OF_EXHAUSTION;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Curse of Exhaustion: Enchant player
// Enchanted player can't cast more than one spell each turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_EXHAUSTION,
        "Curse of Exhaustion",
        "{2}{W}{W}",
        ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(Ability::Static(StaticAbility::CantCast {
        spells: ObjectFilter::spell()
            .nth_or_later_spell_this_turn(2)
            .controlled_by_enchanted_player(),
        casters: Who::Any,
    }))
}
