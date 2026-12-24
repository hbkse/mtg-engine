use crate::ids::KUN_LUN_WARRIOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// K'un-Lun Warrior: When this creature enters, you may sacrifice an artifact or discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KUN_LUN_WARRIOR,
        "K'un-Lun Warrior",
        "{1}{R}",
        &["Human", "Warrior", "Hero"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            // Rules 701.21a, 701.9a.
            cost: ResolutionCost::SacrificeOrDiscard {
                sacrifice: ObjectFilter::permanent().with_type(Artifact),
                discard: ObjectFilter::card_in_hand(),
            },
            then: Some(Box::new(Effect::draw(1))),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice an artifact or discard a card. If you do, draw a card."),
    )
}
