use crate::helpers::*;
use crate::ids::FORCED_WORSHIP;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Forced Worship: Enchant creature
// Enchanted creature can't attack.
// {2}{W}: Return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FORCED_WORSHIP,
        "Forced Worship",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttack,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{2}{W}: Return this Aura to its owner's hand."),
    )
}
