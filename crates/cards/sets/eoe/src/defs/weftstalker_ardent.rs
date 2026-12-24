use crate::helpers::*;
use crate::ids::WEFTSTALKER_ARDENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Weftstalker Ardent: Whenever another creature or artifact you control enters, this creature deals 1 damage to each opponent.
// Warp {R} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEFTSTALKER_ARDENT,
        "Weftstalker Ardent",
        "{2}{R}",
        &["Drix", "Artificer"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(artifact_or_creature().you_control().other()),
            vec![],
            damage_each_opponent(1),
        )
        .with_text("Whenever another creature or artifact you control enters, this creature deals 1 damage to each opponent."),
    )
    .with_ability(Ability::warp("{R}"))
}
