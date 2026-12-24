use crate::helpers::*;
use crate::ids::SERRA_BESTIARY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Serra Bestiary: Enchant creature. At the beginning of your upkeep,
// sacrifice this Aura unless you pay {W}{W}. Enchanted creature can't attack
// or block, and its activated abilities with {T} in their costs can't be
// activated.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SERRA_BESTIARY,
        "Serra Bestiary",
        "{W}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{W}{W}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, sacrifice this Aura unless you pay {W}{W}."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(Ability::Static(
        StaticAbility::cant_be_activated(ObjectFilter::attached()).only_tap_abilities(),
    ))
}
