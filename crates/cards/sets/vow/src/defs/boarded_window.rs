use crate::ids::BOARDED_WINDOW;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Boarded Window: Creatures attacking you get -1/-0.
// At the beginning of each end step, if you were dealt 4 or more damage this turn, exile this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BOARDED_WINDOW, "Boarded Window", "{3}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::creature().attacking_player(ControllerFilter::You),
            power: Amount::Fixed(-1),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::AmountAtLeast {
                    amount: Amount::SumEvents {
                        event: EventFilter::player_dealt_damage(Who::You, None),
                        window: Window::ThisTurn,
                    },
                    n: 4,
                },
                vec![],
                Effect::exile(Objects::This),
            )
            .with_text("At the beginning of each end step, if you were dealt 4 or more damage this turn, exile this artifact."),
        )
}
