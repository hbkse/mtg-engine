use crate::helpers::*;
use crate::ids::CRIMSON_MUCKWADER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Crimson Muckwader: This creature gets +1/+1 as long as you control a Swamp.
// {2}{B}: Regenerate this creature. (The next time this creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRIMSON_MUCKWADER,
        "Crimson Muckwader",
        "{1}{R}",
        &["Lizard"],
        2,
        1,
    )
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().subtype("Swamp"), 1),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{2}{B}: Regenerate this creature."),
    )
}
