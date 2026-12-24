use crate::helpers::*;
use crate::ids::DEADBRIDGE_SHAMAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Deadbridge Shaman: When this creature dies, target opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEADBRIDGE_SHAMAN,
        "Deadbridge Shaman",
        "{2}{B}",
        &["Elf", "Shaman"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::opponent()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .with_text("When this creature dies, target opponent discards a card."),
    )
}
