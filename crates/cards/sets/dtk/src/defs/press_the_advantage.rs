use crate::ids::PRESS_THE_ADVANTAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Press the Advantage: Up to two target creatures each get +2/+2 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PRESS_THE_ADVANTAGE, "Press the Advantage", "{2}{G}{G}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
            Effect::gain_keyword(Objects::EachTarget, Keyword::Trample),
        ]),
    )
}
