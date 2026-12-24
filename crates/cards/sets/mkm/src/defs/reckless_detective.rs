use crate::ids::RECKLESS_DETECTIVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Reckless Detective: Whenever this creature attacks, you may sacrifice an artifact or discard a card. If you do, draw a card and this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_DETECTIVE,
        "Reckless Detective",
        "{1}{R}",
        &["Devil", "Detective"],
        0,
        3,
    )
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::SacrificeOrDiscard {
                sacrifice: ObjectFilter::permanent().with_type(Artifact),
                discard: ObjectFilter::card_in_hand(),
            },
            then: Some(Box::new(Effect::seq(vec![
                Effect::draw(1),
                Effect::pump_self(2, 0),
            ]))),
            otherwise: None,
        })
        .with_text("Whenever this creature attacks, you may sacrifice an artifact or discard a card. If you do, draw a card and this creature gets +2/+0 until end of turn."),
    )
}
