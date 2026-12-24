use crate::helpers::*;
use crate::ids::DYING_WAIL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dying Wail: Enchant creature
// When enchanted creature dies, target player discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::aura(DYING_WAIL, "Dying Wail", "{1}{B}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![TargetSpec::player()],
            discard_for(2, PlayerRef::Target(0)),
        )
        .with_text("When enchanted creature dies, target player discards two cards."),
    )
}
