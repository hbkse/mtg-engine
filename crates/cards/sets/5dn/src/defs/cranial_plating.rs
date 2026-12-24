use crate::helpers::*;
use crate::ids::CRANIAL_PLATING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Cranial Plating: Equipped creature gets +1/+0 for each artifact you control.
// {B}{B}: Attach this Equipment to target creature you control.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CRANIAL_PLATING, "Cranial Plating", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{1}"))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: artifacts_you_control(),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{B}{B}")],
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("{B}{B}: Attach this Equipment to target creature you control."),
        )
}
