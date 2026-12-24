use crate::helpers::*;
use crate::ids::WARBRIAR_BLESSING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Warbriar Blessing: Enchant creature you control
// When this Aura enters, enchanted creature fights up to one target creature you don't control.
// Enchanted creature gets +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WARBRIAR_BLESSING,
        "Warbriar Blessing",
        "{1}{G}",
        creatures_you_control(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature()).optional()],
            Effect::Fight {
                a: Objects::Attached,
                b: Objects::Target(0),
            },
        )
        .with_text("When this Aura enters, enchanted creature fights up to one target creature you don't control."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
}
