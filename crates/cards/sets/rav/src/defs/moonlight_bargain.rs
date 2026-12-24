use crate::ids::MOONLIGHT_BARGAIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};

// Moonlight Bargain: Look at the top five cards of your library. For each card, put that card into your graveyard unless you pay 2 life. Then put the rest into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOONLIGHT_BARGAIN, "Moonlight Bargain", "{3}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 701.20e: a private look, for you alone.
            Effect::LookAt {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(5)),
                },
                player: PlayerRef::Controller,
            },
            Effect::call(
                "remembered",
                Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(5)),
                },
            ),
            // Rule 608.2c: one card at a time, "it" each in turn.
            Effect::ForEachObject {
                what: Objects::named("remembered"),
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Life {
                        amount: Amount::Fixed(2),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::PutIntoGraveyard(Objects::Affected))),
                }),
            },
            // A card that went to the graveyard is no longer tracked.
            Effect::ReturnToHand(Objects::named("remembered")),
        ]),
    )
}
