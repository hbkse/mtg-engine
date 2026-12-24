use crate::ids::WEEPING_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, LibraryPosition, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Weeping Angel: Flash
// First strike, vigilance
// Whenever an opponent casts a creature spell, this creature isn't a creature until end of turn.
// If this creature would deal combat damage to a creature, prevent that damage and that creature's owner shuffles it into their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WEEPING_ANGEL, "Weeping Angel", "{1}{U}{B}", &["Alien", "Angel"], 2, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flash, Keyword::FirstStrike, Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Opponent, ObjectFilter::spell().with_type(CardType::Creature)),
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_types: vec![CardType::Creature],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("Whenever an opponent casts a creature spell, this creature isn't a creature until end of turn."),
        )
        // Rules 615.1a / 615.5.
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: Some(true),
            to: Some(ObjectFilter::creature()),
            to_player: None,
            from: Some(ObjectFilter::attached_self()),
            amount: PreventionAmount::All,
            then: Some(Box::new(Effect::PutIntoLibrary {
                what: Objects::TriggeringOther,
                position: LibraryPosition::Shuffled,
            })),
        }))
}
