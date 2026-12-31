use crate::helpers::*;
use crate::ids::TAKE_TO_THE_STREETS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Take to the Streets: Creatures you control get +2/+2 until end of turn. Citizens you control get an additional +1/+1 and gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    let citizens = || Objects::Matching(ObjectFilter::permanent().you_control().subtype("Citizen"));
    CardDefinition::sorcery(TAKE_TO_THE_STREETS, "Take to the Streets", "{4}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
            Effect::Pump {
                what: citizens(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
            Effect::gain_keyword(citizens(), Keyword::Vigilance),
        ]),
    )
}
