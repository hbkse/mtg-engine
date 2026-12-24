use crate::helpers::*;
use crate::ids::HEALERS_HEADDRESS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Healer's Headdress: Equipped creature gets +0/+2 and has "{T}: Prevent the next 1 damage that would be dealt to any target this turn."
// {W}{W}: Attach this Equipment to target creature you control.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HEALERS_HEADDRESS, "Healer's Headdress", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::equip("{1}"))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 2))
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::prevent_next_damage_to_target(DamageTo::Target(0), Amount::Fixed(1)),
            )
            .with_text(
                "{T}: Prevent the next 1 damage that would be dealt to any target this turn.",
            ),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{W}{W}")],
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("{W}{W}: Attach this Equipment to target creature you control."),
        )
}
