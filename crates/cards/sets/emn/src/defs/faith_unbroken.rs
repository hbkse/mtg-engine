use crate::helpers::*;
use crate::ids::FAITH_UNBROKEN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Faith Unbroken: Enchant creature you control
// When this Aura enters, exile target creature an opponent controls until this Aura leaves the battlefield.
// Enchanted creature gets +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FAITH_UNBROKEN,
        "Faith Unbroken",
        "{3}{W}",
        creatures_you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            // Rule 610.3: until this Aura leaves the battlefield.
            Effect::ExileUntilLeaves {
                what: Objects::Target(0),
                until: Objects::This,
            },
        )
        .with_text("When this Aura enters, exile target creature an opponent controls until this Aura leaves the battlefield."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
}
