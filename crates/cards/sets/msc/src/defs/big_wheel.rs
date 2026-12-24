use crate::ids::BIG_WHEEL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Big Wheel: Trample
// When this Vehicle enters, you may discard a card. If you do, draw a card.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BIG_WHEEL, "Big Wheel", "{2}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            })
            .with_text("When this Vehicle enters, you may discard a card. If you do, draw a card."),
        )
        .with_ability(Ability::crew(2))
}
