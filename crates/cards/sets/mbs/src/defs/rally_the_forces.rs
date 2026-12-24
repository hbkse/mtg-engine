use crate::ids::RALLY_THE_FORCES;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rally the Forces: Attacking creatures get +1/+0 and gain first strike until end of turn.
pub fn card() -> CardDefinition {
    // Rule 611.2c: the attacking creatures as the spell resolves.
    let attackers = || Objects::Matching(ObjectFilter::creature().attacking());
    CardDefinition::instant(RALLY_THE_FORCES, "Rally the Forces", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: attackers(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(attackers(), Keyword::FirstStrike),
        ]),
    )
}
