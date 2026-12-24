use crate::ids::VOLCANIC_RUSH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Volcanic Rush: Attacking creatures get +2/+0 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VOLCANIC_RUSH, "Volcanic Rush", "{4}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::creature().attacking()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::creature().attacking()),
                Keyword::Trample,
            ),
        ]),
    )
}
