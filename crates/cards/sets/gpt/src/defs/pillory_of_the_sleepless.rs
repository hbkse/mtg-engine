use crate::helpers::*;
use crate::ids::PILLORY_OF_THE_SLEEPLESS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Pillory of the Sleepless: Enchant creature
// Enchanted creature can't attack or block.
// Enchanted creature has "At the beginning of your upkeep, you lose 1 life."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PILLORY_OF_THE_SLEEPLESS,
        "Pillory of the Sleepless",
        "{1}{W}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        // "Your" is the enchanted creature's controller.
        ability: Box::new(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                lose(1, mtg_engine_core::effect::PlayerRef::Controller),
            )
            .with_text("At the beginning of your upkeep, you lose 1 life."),
        ),
    }))
}
