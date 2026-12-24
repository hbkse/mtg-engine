use crate::helpers::*;
use crate::ids::KNIGHT_OF_THE_MISTS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Knight of the Mists: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// When this creature enters, you may pay {U}. If you don't, destroy target Knight and it can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_THE_MISTS,
        "Knight of the Mists",
        "{2}{U}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::flanking())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Knight"),
            )],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{U}"),
                    life: 0,
                },
                then: None,
                otherwise: Some(Box::new(Effect::destroy_no_regeneration(Objects::Target(
                    0,
                )))),
            },
        )
        .with_text("When this creature enters, you may pay {U}. If you don't, destroy target Knight and it can't be regenerated."),
    )
}
