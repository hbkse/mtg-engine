use crate::helpers::*;
use crate::ids::HEDGE_TROLL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hedge Troll: This creature gets +1/+1 as long as you control a Plains.
// {W}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEDGE_TROLL,
        "Hedge Troll",
        "{2}{G}",
        &["Troll", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().subtype("Plains").you_control(), 1),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(
        Ability::activated(vec![mana("{W}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{W}: Regenerate this creature."),
    )
}
