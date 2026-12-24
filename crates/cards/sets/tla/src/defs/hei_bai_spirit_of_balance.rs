use crate::helpers::{artifact_or_creature, plus_one};
use crate::ids::HEI_BAI_SPIRIT_OF_BALANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Hei Bai, Spirit of Balance: Whenever Hei Bai enters or attacks, you may sacrifice another creature or artifact. If you do, put two +1/+1 counters on Hei Bai.
// When Hei Bai leaves the battlefield, put its counters on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEI_BAI_SPIRIT_OF_BALANCE,
        "Hei Bai, Spirit of Balance",
        "{2}{W/B}{W/B}",
        &["Bear", "Spirit"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: artifact_or_creature().you_control().other(),
                },
                then: Some(Box::new(plus_one(Objects::This, 2))),
                otherwise: None,
            },
        )
        .with_text("Whenever Hei Bai enters or attacks, you may sacrifice another creature or artifact. If you do, put two +1/+1 counters on Hei Bai."),
    )
    .with_ability(
        // Rule 122.8: the counters it had as it last existed.
        Ability::triggered(
            Trigger::this_leaves(),
            vec![TargetSpec::creature().you_control()],
            Effect::PutItsCounters {
                from: Objects::This,
                on: Objects::Target(0),
            },
        )
        .with_text("When Hei Bai leaves the battlefield, put its counters on target creature you control."),
    )
}
