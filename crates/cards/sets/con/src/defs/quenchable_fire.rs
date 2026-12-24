use crate::ids::QUENCHABLE_FIRE;
use mtg_engine_core::ability::{Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Quenchable Fire: Quenchable Fire deals 3 damage to target player or planeswalker. It deals an additional 3 damage to that player or planeswalker at the beginning of your next upkeep step unless that player or that planeswalker's controller pays {U} before that step.
pub fn card() -> CardDefinition {
    // Rules 603.7 / 116.2c: the later damage is a delayed triggered
    // ability; paying {U} before it triggers is a special action of the
    // damaged player, or of the planeswalker's controller.
    let later = |payer: PlayerRef| {
        Effect::delayed(
            DelayedAt::NextTime(Box::new(Trigger::step_begins(Step::Upkeep, Who::You))),
            Effect::damage(3, 0),
        )
        .unless_paid_before(payer, ManaCost::parse("{U}").unwrap())
    };
    CardDefinition::sorcery(QUENCHABLE_FIRE, "Quenchable Fire", "{3}{R}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::seq(vec![
            Effect::damage(3, 0),
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent(),
                },
                later(PlayerRef::ControllerOfTarget(0)),
                later(PlayerRef::Target(0)),
            ),
        ]),
    )
}
