use crate::ids::SHEFET_MONITOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shefet Monitor: Cycling {3}{G} ({3}{G}, Discard this card: Draw a card.)
// When you cycle this card, you may search your library for a basic land card or a Desert card, put it onto the battlefield, then shuffle. (Do this before you draw.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHEFET_MONITOR, "Shefet Monitor", "{5}{G}", &["Lizard"], 6, 5).with_ability(Ability::cycling("{3}{G}")).with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().any_of(vec![
                        ObjectFilter::basic_land_card_in_library(),
                        ObjectFilter::card_in_library().subtype("Desert"),
                    ]),
                    1,
                    CardDestination::Battlefield,
                )),
            },
        )
        .with_text("When you cycle this card, you may search your library for a basic land card or a Desert card, put it onto the battlefield, then shuffle."),
    )
}
