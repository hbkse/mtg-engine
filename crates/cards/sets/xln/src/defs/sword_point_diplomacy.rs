use crate::ids::SWORD_POINT_DIPLOMACY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sword-Point Diplomacy: Reveal the top three cards of your library. For each of those cards, put that card into your hand unless any opponent pays 3 life. Then exile the rest.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(3)),
    };
    CardDefinition::sorcery(SWORD_POINT_DIPLOMACY, "Sword-Point Diplomacy", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Reveal(top()),
            Effect::call("remembered", top()),
            Effect::ForEachObject {
                what: Objects::named("remembered"),
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::EachOpponent,
                    cost: ResolutionCost::Life {
                        amount: Amount::Fixed(3),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::ReturnToHand(Objects::Affected))),
                }),
            },
            // The cards still in the library: the rest.
            Effect::exile(Objects::named("remembered")),
        ]),
    )
}
