use crate::ids::GOD_PHARAOHS_STATUE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// God-Pharaoh's Statue: Spells your opponents cast cost {2} more to cast.
// At the beginning of your end step, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GOD_PHARAOHS_STATUE, "God-Pharaoh's Statue", "{6}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::CostIncrease {
            spells: ObjectFilter::spell().with(Predicate::Controller(ControllerFilter::Opponent)),
            amount: 2,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your end step, each opponent loses 1 life."),
        )
}
