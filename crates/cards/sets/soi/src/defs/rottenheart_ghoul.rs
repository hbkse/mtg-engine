use crate::helpers::*;
use crate::ids::ROTTENHEART_GHOUL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Rottenheart Ghoul: When this creature dies, target player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROTTENHEART_GHOUL,
        "Rottenheart Ghoul",
        "{3}{B}",
        &["Zombie"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .with_text("When this creature dies, target player discards a card."),
    )
}
