use crate::ids::POWER_SURGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Power Surge: At the beginning of each player's upkeep, this enchantment deals X damage to that player, where X is the number of untapped lands they controlled at the beginning of this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(POWER_SURGE, "Power Surge", "{R}{R}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            // Rules 500.1 / 608.2h: the lands untapped as the turn began,
            // under that player's control then, recorded for the turn
            // (counted even if they've left or changed control since).
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::CountEvents {
                    event: EventFilter::new(EventKind::UntappedAsTurnBegan)
                        .object(ObjectFilter::permanent().with_type(CardType::Land))
                        .with(EventPredicate::PlayerIs(PlayerRef::Triggering)),
                    window: Window::ThisTurn,
                },
            },
        )
        .with_text("At the beginning of each player's upkeep, this enchantment deals X damage to that player, where X is the number of untapped lands they controlled at the beginning of this turn."),
    )
}
