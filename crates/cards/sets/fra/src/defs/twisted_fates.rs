use crate::helpers::*;
use crate::ids::TWISTED_FATES;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Twisted Fates: Destroy target nonland permanent. Put a +1/+1 counter on each creature target player controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TWISTED_FATES, "Twisted Fates", "{2}{W}{W}{B}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().not_type(CardType::Land)),
            TargetSpec::player().separate_word(),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            put_counters(
                Objects::Matching(ObjectFilter::creature().controlled_by_target(1)),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        ]),
    )
}
