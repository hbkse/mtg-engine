use crate::helpers::*;
use crate::ids::SILKGUARD;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Silkguard: Put a +1/+1 counter on each of up to X target creatures you control.
// Auras, Equipment, and modified creatures you control gain hexproof until end of turn. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SILKGUARD, "Silkguard", "{X}{G}").spell(
        vec![TargetSpec::creature().you_control().up_to_x()],
        Effect::seq(vec![
            put_counters(Objects::EachTarget, CounterKind::PlusOnePlusOne, 1),
            // Rules 608.2c / 700.9: the creatures it has just modified too.
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::permanent().you_control().any_of(vec![
                    ObjectFilter::permanent().subtype("Aura").subtype("Equipment"),
                    ObjectFilter::creature().modified(true),
                ])),
                Keyword::Hexproof,
            ),
        ]),
    )
}
