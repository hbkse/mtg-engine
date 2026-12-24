use crate::helpers::*;
use crate::ids::CALIGO_SKIN_WITCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, PlayerRef};

// Caligo Skin-Witch: Kicker {3}{B} (You may pay an additional {3}{B} as you cast this spell.)
// When this creature enters, if it was kicked, each opponent discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALIGO_SKIN_WITCH,
        "Caligo Skin-Witch",
        "{1}{B}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(Ability::kicker("{3}{B}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            discard_for(2, PlayerRef::EachOpponent),
        )
        .with_text(
            "When this creature enters, if it was kicked, each opponent discards two cards.",
        ),
    )
}
