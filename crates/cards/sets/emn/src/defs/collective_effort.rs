use crate::ids::COLLECTIVE_EFFORT;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Collective Effort: Escalate—Tap an untapped creature you control. (Pay this cost for each mode chosen beyond the first.)
// Choose one or more —
// • Destroy target creature with power 4 or greater.
// • Destroy target enchantment.
// • Put a +1/+1 counter on each creature target player controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COLLECTIVE_EFFORT, "Collective Effort", "{1}{W}{W}")
        .modal_choose(
            3,
            false,
            vec![
                (
                    vec![TargetSpec::object(ObjectFilter::creature().with(
                        Predicate::Power {
                            min: Some(4),
                            max: None,
                        },
                    ))],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::player()],
                    Effect::PutCounters {
                        on: Objects::Matching(
                            ObjectFilter::creature()
                                .controlled_by(ControllerFilter::TargetPlayer(0)),
                        ),
                        counter: mtg_engine_core::object::CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                ),
            ],
        )
        .choosing_at_least(1)
        .escalate_with(vec![Cost::tap_matching(
            ObjectFilter::creature().you_control(),
            1,
        )])
}
