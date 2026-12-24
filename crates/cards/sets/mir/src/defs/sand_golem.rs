use crate::helpers::*;
use crate::ids::SAND_GOLEM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Sand Golem: When a spell or ability an opponent controls causes you to discard this card, return this card from your graveyard to the battlefield with a +1/+1 counter on it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAND_GOLEM, "Sand Golem", "{5}", &["Golem"], 3, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::DiscardThisCausedBy(Who::Opponent),
                vec![],
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    tapped: false,
                    counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
                    under: None,
                    attached_to: None,
                }),
            )
            .with_text("When a spell or ability an opponent controls causes you to discard this card, return this card from your graveyard to the battlefield with a +1/+1 counter on it at the beginning of the next end step."),
        )
}
