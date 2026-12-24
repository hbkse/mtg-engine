use crate::helpers::*;
use crate::ids::SORCERERS_BROOM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Sorcerer's Broom: Whenever you sacrifice another permanent, you may pay {3}. If you do, create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SORCERERS_BROOM,
        "Sorcerer's Broom",
        "{2}",
        &["Spirit"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control().other()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{3}"),
                    life: 0,
                },
                then: Some(Box::new(token_copy(Objects::This, Default::default()))),
                otherwise: None,
            },
        )
        .with_text("Whenever you sacrifice another permanent, you may pay {3}. If you do, create a token that's a copy of this creature."),
    )
}
