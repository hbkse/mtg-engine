use crate::helpers::*;
use crate::ids::SUPERNATURAL_RESCUE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Supernatural Rescue: This spell has flash as long as you control a Spirit.
// When you cast this spell, tap up to two target creatures you don't control.
// Enchant creature you control
// Enchanted creature gets +1/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SUPERNATURAL_RESCUE,
        "Supernatural Rescue",
        "{3}{W}",
        creatures_you_control(),
    )
    .with_ability(Ability::has_flash_as_long_as(you_control_one(
        ObjectFilter::permanent().subtype("Spirit"),
    )))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![TargetSpec::object(opponents_creature()).up_to(Amount::Fixed(2))],
            Effect::Tap(Objects::EachTarget),
        )
        .with_text("When you cast this spell, tap up to two target creatures you don't control."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(2),
    }))
}
