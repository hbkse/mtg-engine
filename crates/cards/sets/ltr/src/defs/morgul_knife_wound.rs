use crate::helpers::*;
use crate::ids::MORGUL_KNIFE_WOUND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Morgul-Knife Wound: Enchant creature
// Enchanted creature gets -3/-0 and has "At the beginning of your upkeep, exile this creature unless you pay 2 life."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MORGUL_KNIFE_WOUND,
        "Morgul-Knife Wound",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), -3, 0))
    .with_ability(have(
        ObjectFilter::attached(),
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost(""),
                    life: 2,
                },
                then: None,
                // Only while it's still that permanent (rule 400.7).
                otherwise: Some(Box::new(Effect::exile(Objects::Matching(
                    ObjectFilter::attached_self(),
                )))),
            },
        )
        .with_text("At the beginning of your upkeep, exile this creature unless you pay 2 life."),
    ))
}
