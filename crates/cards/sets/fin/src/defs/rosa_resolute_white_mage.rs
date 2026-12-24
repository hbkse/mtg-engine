use crate::helpers::*;
use crate::ids::ROSA_RESOLUTE_WHITE_MAGE;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Keyword::Reach, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Rosa, Resolute White Mage: Reach (This creature can block creatures with flying.)
// At the beginning of combat on your turn, put a +1/+1 counter on target creature you control. It gains lifelink until end of turn. (Damage dealt by the creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROSA_RESOLUTE_WHITE_MAGE,
        "Rosa, Resolute White Mage",
        "{3}{W}",
        &["Human", "Noble", "Cleric"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
                Effect::gain_keyword(Objects::Target(0), Lifelink),
            ]),
        )
        .with_text("At the beginning of combat on your turn, put a +1/+1 counter on target creature you control. It gains lifelink until end of turn."),
    )
}
