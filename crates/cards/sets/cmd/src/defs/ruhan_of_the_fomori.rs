use crate::helpers::*;
use crate::ids::RUHAN_OF_THE_FOMORI;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Ruhan of the Fomori: At the beginning of combat on your turn, choose an opponent at random. Ruhan attacks that player this combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUHAN_OF_THE_FOMORI, "Ruhan of the Fomori", "{1}{U}{R}{W}", &["Giant", "Warrior"], 7, 7)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                // Two players: the opponent chosen at random is the only one.
                Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                    Objects::This,
                    Restriction::AttacksPlayerIfAble(Who::Opponent),
                ))),
            )
            .with_text("At the beginning of combat on your turn, choose an opponent at random. Ruhan attacks that player this combat if able."),
        )
}
