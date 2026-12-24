use crate::helpers::*;
use crate::ids::SAFEWRIGHT_CAVALRY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Safewright Cavalry: This creature can't be blocked by more than one creature.
// {5}: Target Elf you control gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAFEWRIGHT_CAVALRY,
        "Safewright Cavalry",
        "{3}{G}",
        &["Elf", "Warrior"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MaxBlockers(1),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{5}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().you_control().subtype("Elf"),
            )],
            Effect::pump(0, 2, 2),
        )
        .with_text("{5}: Target Elf you control gets +2/+2 until end of turn."),
    )
}
