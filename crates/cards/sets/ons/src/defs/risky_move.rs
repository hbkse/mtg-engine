use crate::helpers::*;
use crate::ids::RISKY_MOVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::*;

// Risky Move: At the beginning of each player's upkeep, that player gains control of this enchantment.
// When you gain control of this enchantment from another player, choose a creature you control and an opponent. Flip a coin. If you lose the flip, that opponent gains control of that creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RISKY_MOVE, "Risky Move", "{3}{R}{R}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::GainControl {
                    what: Objects::This,
                    player: PlayerRef::Triggering,
                    until_end_of_turn: false,
                },
            )
            .with_text("At the beginning of each player's upkeep, that player gains control of this enchantment."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::gains_control(Who::You, Who::Opponent)
                        .object(ObjectFilter::attached_self()),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                        .named("chosen"),
                    Effect::flip_coin(
                        None,
                        Some(Effect::GainControl {
                            what: Objects::named("chosen"),
                            player: PlayerRef::EachOpponent,
                            until_end_of_turn: false,
                        }),
                    ),
                ]),
            )
            .with_text("When you gain control of this enchantment from another player, choose a creature you control and an opponent. Flip a coin. If you lose the flip, that opponent gains control of that creature."),
        )
}
