use crate::ids::AMARETH_THE_LUSTROUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Amareth, the Lustrous: Flying
// Whenever another permanent you control enters, look at the top card of your library. If it shares a card type with that permanent, you may reveal that card and put it into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMARETH_THE_LUSTROUS, "Amareth, the Lustrous", "{3}{G}{W}{U}", &["Dragon"], 6, 6)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().other()),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(1),
                // Rule 608.2h: that permanent as it is, or last existed.
                filter: ObjectFilter::card_in_library().shares(
                    SharedQuality::CardType,
                    ObjectFilter::permanent().among(Objects::Triggering),
                ),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("Whenever another permanent you control enters, look at the top card of your library. If it shares a card type with that permanent, you may reveal that card and put it into your hand."),
    )
}
