use crate::ids::STONEHORN_DIGNITARY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Stonehorn Dignitary: When this creature enters, target opponent skips their next combat phase.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONEHORN_DIGNITARY,
        "Stonehorn Dignitary",
        "{3}{W}",
        &["Rhino", "Soldier"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::skip_next_combat_phase(PlayerRef::Target(0)),
        )
        .with_text("When this creature enters, target opponent skips their next combat phase."),
    )
}
