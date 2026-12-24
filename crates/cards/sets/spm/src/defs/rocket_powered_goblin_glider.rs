use crate::helpers::*;
use crate::ids::ROCKET_POWERED_GOBLIN_GLIDER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Rocket-Powered Goblin Glider: When this Equipment enters, if it was cast from your graveyard, attach it to target creature you control.
// Equipped creature gets +2/+0 and has flying and haste.
// Equip {2}
// Mayhem {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        ROCKET_POWERED_GOBLIN_GLIDER,
        "Rocket-Powered Goblin Glider",
        "{3}",
        "{2}",
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent()
                    .cast_from(FilterZone::Graveyard)
                    .you_own(),
            },
            vec![TargetSpec::object(creatures_you_control())],
            Effect::Attach {
                what: Objects::This,
                to: Objects::Target(0),
            },
        )
        .with_text("When this Equipment enters, if it was cast from your graveyard, attach it to target creature you control."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
    .with_ability(Ability::grant(ObjectFilter::attached(), Haste))
    .with_ability(Ability::mayhem("{2}"))
}
