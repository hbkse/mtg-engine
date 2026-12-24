use crate::helpers::*;
use crate::ids::GREEN_GOBLIN_NEMESIS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Green Goblin, Nemesis: Flying
// Whenever you discard a nonland card, put a +1/+1 counter on target Goblin you control.
// Whenever you discard a land card, create a tapped Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREEN_GOBLIN_NEMESIS,
        "Green Goblin, Nemesis",
        "{2}{B}{R}",
        &["Goblin", "Human", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::discarded(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land)),
            ),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Goblin").you_control(),
            )],
            plus_counter(0),
        )
        .with_text("Whenever you discard a nonland card, put a +1/+1 counter on target Goblin you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::discarded(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land)),
            ),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("spe", token_ids::TREASURE)),
                count: Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("Whenever you discard a land card, create a tapped Treasure token."),
    )
}
