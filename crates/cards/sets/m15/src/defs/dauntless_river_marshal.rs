use crate::helpers::*;
use crate::ids::DAUNTLESS_RIVER_MARSHAL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dauntless River Marshal: This creature gets +1/+1 as long as you control an Island.
// {3}{U}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUNTLESS_RIVER_MARSHAL,
        "Dauntless River Marshal",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().subtype("Island"), 1),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{3}{U}: Tap target creature."),
    )
}
