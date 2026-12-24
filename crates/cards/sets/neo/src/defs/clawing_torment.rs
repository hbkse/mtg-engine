use crate::helpers::*;
use crate::ids::CLAWING_TORMENT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Clawing Torment: Enchant artifact or creature
// As long as enchanted permanent is a creature, it gets -1/-1 and can't block.
// Enchanted permanent has "At the beginning of your upkeep, you lose 1 life."
pub fn card() -> CardDefinition {
    let is_creature = Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::creature(),
    };
    CardDefinition::aura(
        CLAWING_TORMENT,
        "Clawing Torment",
        "{B}",
        artifact_or_creature(),
    )
    .with_ability(Ability::as_long_as(
        is_creature.clone(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(-1),
            toughness: Amount::Fixed(-1),
        },
    ))
    .with_ability(Ability::as_long_as(
        is_creature,
        StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBlock,
        },
    ))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                lose(1, PlayerRef::Controller),
            )
            .with_text("At the beginning of your upkeep, you lose 1 life."),
        ),
    }))
}
