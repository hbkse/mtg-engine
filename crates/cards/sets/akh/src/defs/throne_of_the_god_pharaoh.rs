use crate::helpers::*;
use crate::ids::THRONE_OF_THE_GOD_PHARAOH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Throne of the God-Pharaoh: At the beginning of your end step, each opponent loses life equal to the number of tapped creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THRONE_OF_THE_GOD_PHARAOH, "Throne of the God-Pharaoh", "{2}").legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: count(creatures_you_control().tapped(true)),
            },
        )
        .with_text("At the beginning of your end step, each opponent loses life equal to the number of tapped creatures you control."),
    )
}
