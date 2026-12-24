use crate::helpers::*;
use crate::ids::BLOODCHIEF_ASCENSION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity, That};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Bloodchief Ascension: At the beginning of each end step, if an opponent lost 2 or more life this turn, you may put a quest counter on this enchantment. (Damage causes loss of life.)
// Whenever a card is put into an opponent's graveyard from anywhere, if this enchantment has three or more quest counters on it, you may have that player lose 2 life. If you do, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLOODCHIEF_ASCENSION, "Bloodchief Ascension", "{B}")
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::AmountAtLeast {
                    amount: Amount::SumEvents {
                        event: EventFilter::life_lost(Who::Opponent),
                        window: Window::ThisTurn,
                    },
                    n: 2,
                },
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("quest"), 1)),
                },
            )
            .with_text("At the beginning of each end step, if an opponent lost 2 or more life this turn, you may put a quest counter on this enchantment. (Damage causes loss of life.)"),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::On(
                    EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .owned_by(ControllerFilter::Opponent)
                                .token(false),
                        ),
                ),
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("quest")),
                    },
                    n: 3,
                },
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        lose(2, PlayerRef::OwnerOf(That::Triggering)),
                        Effect::gain_life(2),
                    ])),
                },
            )
            .with_text("Whenever a card is put into an opponent's graveyard from anywhere, if this enchantment has three or more quest counters on it, you may have that player lose 2 life. If you do, you gain 2 life."),
        )
}
