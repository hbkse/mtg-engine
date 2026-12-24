use crate::helpers::*;
use crate::ids::STORM_THE_SEEDCORE;
use mtg_engine_core::ability::Keyword::{Trample, Vigilance};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Storm the Seedcore: Distribute four +1/+1 counters among up to four target creatures you control. Creatures you control gain vigilance and trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STORM_THE_SEEDCORE, "Storm the Seedcore", "{2}{G}{G}").spell(
        // Rules 115.6 / 601.2d: none, or each target gets at least one.
        vec![
            TargetSpec::creature()
                .you_control()
                .divided_among_up_to(4, 4),
        ],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::EachTarget,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Listings,
            },
            // Rule 611.2c: the creatures are fixed as it resolves.
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Vigilance),
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
        ]),
    )
}
