use crate::ids::UTILITY_KNIFE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Utility Knife: When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +1/+1.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(UTILITY_KNIFE, "Utility Knife", "{1}", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
