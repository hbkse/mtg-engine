use crate::helpers::*;
use crate::ids::MELTSTRIDERS_RESOLVE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Meltstrider's Resolve: Enchant creature you control
// When this Aura enters, enchanted creature fights up to one target creature an opponent controls. (Each deals damage equal to its power to the other.)
// Enchanted creature gets +0/+2 and can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MELTSTRIDERS_RESOLVE,
        "Meltstrider's Resolve",
        "{G}",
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
        .with_text("When this Aura enters, enchanted creature fights up to one target creature an opponent controls."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::MaxBlockers(1),
    }))
}
