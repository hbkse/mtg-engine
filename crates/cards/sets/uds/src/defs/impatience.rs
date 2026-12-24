use crate::ids::IMPATIENCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::turn::Step;

// Impatience: At the beginning of each player's end step, if that player didn't cast a spell this turn, this enchantment deals 2 damage to that player.
pub fn card() -> CardDefinition {
    // Rule 603.4: an intervening "if", checked as it triggers and as it
    // resolves.
    CardDefinition::enchantment(IMPATIENCE, "Impatience", "{2}{R}").with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::Not(Box::new(Condition::Happened {
                event: EventFilter::new(EventKind::SpellCast)
                    .with(EventPredicate::PlayerIs(PlayerRef::Triggering)),
                window: Window::ThisTurn,
            })),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("At the beginning of each player's end step, if that player didn't cast a spell this turn, this enchantment deals 2 damage to that player."),
    )
}
