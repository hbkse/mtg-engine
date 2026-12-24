use crate::helpers::*;
use crate::ids::BRAZEN_CANNONADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Brazen Cannonade: Whenever an attacking creature you control dies, this enchantment deals 2 damage to each opponent.
// Raid — At the beginning of each of your postcombat main phases, if you attacked this turn, exile the top card of your library. Until end of combat on your next turn, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BRAZEN_CANNONADE, "Brazen Cannonade", "{3}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().attacking()),
                vec![],
                each_opponent_damage(2),
            )
            .with_text("Whenever an attacking creature you control dies, this enchantment deals 2 damage to each opponent."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::PostcombatMain, Who::You),
                Condition::you_attacked_this_turn(),
                vec![],
                may_play_top(1, None, PlayUntil::EndOfCombatOnYourNextTurn),
            )
            .with_text("Raid — At the beginning of each of your postcombat main phases, if you attacked this turn, exile the top card of your library. Until end of combat on your next turn, you may play that card."),
        )
}
