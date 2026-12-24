use crate::helpers::*;
use crate::ids::SUPER_SOLDIER_SERUM;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Super-Soldier Serum: Enchant creature
// Enchanted creature gets +2/+2, has first strike and vigilance, and is a legendary Soldier in addition to its other types.
// Whenever enchanted creature attacks or blocks, attach any number of target Equipment you control to it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SUPER_SOLDIER_SERUM,
        "Super-Soldier Serum",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), FirstStrike))
    .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
    .with_ability(becomes(CharacteristicChanges {
        add_supertypes: vec![Supertype::Legendary],
        add_subtypes: strings(&["Soldier"]),
        ..Default::default()
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::attacks(ObjectFilter::attached()),
                Trigger::Blocks {
                    what: ObjectFilter::attached(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Equipment").you_control(),
            )
            .any_number()],
            Effect::Attach {
                what: Objects::EachTarget,
                to: Objects::Triggering,
            },
        )
        .with_text("Whenever enchanted creature attacks or blocks, attach any number of target Equipment you control to it."),
    )
}
