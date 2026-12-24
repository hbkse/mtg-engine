use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

pub fn token() -> CardDefinition {
    creature("Alien Angel", &[Color::Black], &["Alien", "Angel"], 2, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::FirstStrike, Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::Opponent,
                    ObjectFilter::spell().with_type(CardType::Creature),
                ),
                vec![],
                // Rule 205.1a: without the card type it has no creature
                // types either.
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_types: vec![CardType::Creature],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("Whenever an opponent casts a creature spell, this permanent isn't a creature until end of turn."),
        )
}
