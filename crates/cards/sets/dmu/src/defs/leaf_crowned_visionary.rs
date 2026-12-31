use crate::helpers::*;
use crate::ids::LEAF_CROWNED_VISIONARY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Leaf-Crowned Visionary: Other Elves you control get +1/+1.
// Whenever you cast an Elf spell, you may pay {G}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEAF_CROWNED_VISIONARY,
        "Leaf-Crowned Visionary",
        "{G}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .you_control()
            .subtype("Elf")
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().subtype("Elf")),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{G}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast an Elf spell, you may pay {G}. If you do, draw a card."),
    )
}
