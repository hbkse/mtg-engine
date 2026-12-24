use crate::helpers::*;
use crate::ids::ARCBOUND_OVERSEER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Arcbound Overseer: At the beginning of your upkeep, put a +1/+1 counter on each creature you control with modular.
// Modular 6 (This creature enters with six +1/+1 counters on it. When it dies, you may put its +1/+1 counters on target artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCBOUND_OVERSEER, "Arcbound Overseer", "{8}", &["Golem"], 0, 0)
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            put_counters(
                Objects::Matching(creatures_you_control().with_keyword_ability(KeywordAbility::Modular, true)),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        )
        .with_text("At the beginning of your upkeep, put a +1/+1 counter on each creature you control with modular."),
    )
    .modular(6)
}
