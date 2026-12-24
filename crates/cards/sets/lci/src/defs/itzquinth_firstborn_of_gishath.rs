use crate::helpers::*;
use crate::ids::ITZQUINTH_FIRSTBORN_OF_GISHATH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, Quantity, ResolutionCost};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Itzquinth, Firstborn of Gishath: Haste
// When Itzquinth enters, you may pay {2}. When you do, target Dinosaur you control deals damage equal to its power to another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ITZQUINTH_FIRSTBORN_OF_GISHATH,
        "Itzquinth, Firstborn of Gishath",
        "{R}{G}",
        &["Dinosaur"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: ManaCost::parse("{2}").unwrap(),
                life: 0,
            },
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![
                    TargetSpec::object(ObjectFilter::permanent().subtype("Dinosaur").you_control()),
                    TargetSpec::object(ObjectFilter::creature().other_than_target(0)),
                ],
                effect: Box::new(deals_its(0, 1, Quantity::Power)),
            })),
            otherwise: None,
        })
        .with_text("When Itzquinth enters, you may pay {2}. When you do, target Dinosaur you control deals damage equal to its power to another target creature."),
    )
}
