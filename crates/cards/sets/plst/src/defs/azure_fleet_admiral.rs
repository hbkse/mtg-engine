use crate::ids::AZURE_FLEET_ADMIRAL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Azure Fleet Admiral: When this creature enters, you become the monarch.
// This creature can't be blocked by creatures the monarch controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZURE_FLEET_ADMIRAL,
        "Azure Fleet Admiral",
        "{3}{U}",
        &["Human", "Pirate"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When this creature enters, you become the monarch."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().controlled_by(ControllerFilter::Monarch),
        ),
    }))
}
