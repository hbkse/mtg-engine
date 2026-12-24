use crate::helpers::*;
use crate::ids::DISPLACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Displace: Exile up to two target creatures you control, then return those cards to the battlefield under their owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISPLACE, "Displace", "{2}{U}").spell(
        vec![TargetSpec::object(creatures_you_control()).up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            // Rule 400.7j: the cards as they are in exile now.
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    )
}
