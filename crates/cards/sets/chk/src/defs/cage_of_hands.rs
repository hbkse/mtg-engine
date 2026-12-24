use crate::helpers::*;
use crate::ids::CAGE_OF_HANDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Cage of Hands: Enchant creature
// Enchanted creature can't attack or block.
// {1}{W}: Return this Aura to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CAGE_OF_HANDS,
        "Cage of Hands",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{1}{W}: Return this Aura to its owner's hand."),
    )
}
