use crate::helpers::*;
use crate::ids::THE_BOOK_OF_VILE_DARKNESS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// The Book of Vile Darkness: At the beginning of your end step, if you lost 2 or more life this turn, create a 2/2 black Zombie creature token.
// {T}, Exile The Book of Vile Darkness and artifacts you control named Eye of Vecna and Hand of Vecna: Create Vecna, a legendary 8/8 black Zombie God creature token with indestructible and all triggered abilities of the exiled cards.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_BOOK_OF_VILE_DARKNESS, "The Book of Vile Darkness", "{B}{B}{B}")
        .legendary()
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::You),
                Condition::AmountAtLeast {
                    amount: Amount::SumEvents {
                        event: EventFilter::life_lost(Who::You),
                        window: Window::ThisTurn,
                    },
                    n: 2,
                },
                vec![],
                Effect::create_tokens(token("afr", token_ids::ZOMBIE_2_2_BLACK), 1),
            )
            .with_text("At the beginning of your end step, if you lost 2 or more life this turn, create a 2/2 black Zombie creature token."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::ExileThis,
                    Cost::ExileMatching(ObjectFilter::permanent().with_type(CardType::Artifact).you_control().named("Eye of Vecna")),
                    Cost::ExileMatching(ObjectFilter::permanent().with_type(CardType::Artifact).you_control().named("Hand of Vecna")),
                ],
                vec![],
                Effect::CreateTokenWithTriggeredAbilitiesOf {
                    token: Box::new(token("afr", token_ids::VECNA)),
                    of: vec![Objects::This, Objects::ExiledForCost],
                },
            )
            .with_text("{T}, Exile The Book of Vile Darkness and artifacts you control named Eye of Vecna and Hand of Vecna: Create Vecna, a legendary 8/8 black Zombie God creature token with indestructible and all triggered abilities of the exiled cards."),
        )
}
