use crate::helpers::*;
use crate::ids::POSSESSED_GOAT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;

// Possessed Goat: {3}, Discard a card: Put three +1/+1 counters on this creature and it becomes a black Demon in addition to its other colors and types. Activate only once.
pub fn card() -> CardDefinition {
    CardDefinition::creature(POSSESSED_GOAT, "Possessed Goat", "{W}", &["Goat"], 1, 1)
        .with_ability(
            Ability::Activated(ActivatedAbility {
                once_ever: true,
                ..ActivatedAbility::new(
                    vec![mana("{3}"), Cost::DiscardCard],
                    vec![],
                    Effect::seq(vec![
                        Effect::PutCounters {
                            on: Objects::This,
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(3),
                        },
                        // Rule 611.2a: no duration, so it lasts.
                        Effect::Continuous {
                            what: Objects::This,
                            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                add_colors: vec![Color::Black],
                                add_subtypes: vec!["Demon".to_string()],
                                ..Default::default()
                            }),
                            until_end_of_turn: false,
                        },
                    ]),
                )
            })
            .with_text("{3}, Discard a card: Put three +1/+1 counters on this creature and it becomes a black Demon in addition to its other colors and types. Activate only once."),
        )
}
