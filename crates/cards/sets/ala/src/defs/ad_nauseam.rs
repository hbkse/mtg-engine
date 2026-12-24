use crate::ids::AD_NAUSEAM;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ad Nauseam: Reveal the top card of your library and put that card into your hand. You lose life equal to its mana value. You may repeat this process any number of times.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AD_NAUSEAM, "Ad Nauseam", "{3}{B}{B}").spell(
        vec![],
        // Rule 608.2c: "repeat this process".
        Effect::may_repeat(Effect::seq(vec![
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            }),
            Effect::ReturnToHand(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            })
            .named("returned"),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::named("returned"),
                    what: Quantity::ManaValue,
                },
            },
        ])),
    )
}
