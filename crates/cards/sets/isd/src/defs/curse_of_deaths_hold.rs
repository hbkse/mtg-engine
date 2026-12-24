use crate::ids::CURSE_OF_DEATHS_HOLD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Curse of Death's Hold: Enchant player
// Creatures enchanted player controls get -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::aura_enchanting_player(
        CURSE_OF_DEATHS_HOLD,
        "Curse of Death's Hold",
        "{3}{B}{B}",
        mtg_engine_core::target::ControllerFilter::Any,
    )
    .with_subtypes(&["Aura", "Curse"])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::creature().controlled_by_enchanted_player(),
        power: Amount::Fixed(-1),
        toughness: Amount::Fixed(-1),
    }))
}
