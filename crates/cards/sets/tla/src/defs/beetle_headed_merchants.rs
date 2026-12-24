use crate::helpers::*;
use crate::ids::BEETLE_HEADED_MERCHANTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Beetle-Headed Merchants: Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, draw a card and put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEETLE_HEADED_MERCHANTS,
        "Beetle-Headed Merchants",
        "{4}{B}",
        &["Human", "Citizen"],
        5,
        4,
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: artifact_or_creature().you_control().other(),
            },
            then: Some(Box::new(Effect::seq(vec![
                Effect::draw(1),
                plus_one(Objects::This, 1),
            ]))),
            otherwise: None,
        })
        .with_text("Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, draw a card and put a +1/+1 counter on this creature."),
    )
}
