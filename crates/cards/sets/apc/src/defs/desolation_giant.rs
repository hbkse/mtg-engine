use crate::helpers::*;
use crate::ids::DESOLATION_GIANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Desolation Giant: Kicker {W}{W} (You may pay an additional {W}{W} as you cast this spell.)
// When this creature enters, destroy all other creatures you control. If it was kicked, destroy all other creatures instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESOLATION_GIANT,
        "Desolation Giant",
        "{2}{R}{R}",
        &["Giant"],
        3,
        3,
    )
    .with_ability(Ability::kicker("{W}{W}"))
    .with_ability(
        Ability::when_enters(Effect::if_else(
            Condition::Kicked,
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().other())),
            Effect::Destroy(Objects::Matching(creatures_you_control().other())),
        ))
        .with_text("When this creature enters, destroy all other creatures you control. If it was kicked, destroy all other creatures instead."),
    )
}
