use crate::ids::STAMPEDE;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Stampede: Attacking creatures get +1/+0 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    // Rule 611.2c: the affected creatures are fixed as it resolves.
    let attacking = || Objects::Matching(ObjectFilter::creature().attacking());
    CardDefinition::instant(STAMPEDE, "Stampede", "{1}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Pump {
                what: attacking(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(attacking(), Trample),
        ]),
    )
}
