use crate::helpers::*;
use crate::ids::THE_WARRING_TRIAD;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Warring Triad: Flying, trample, haste
// As long as there are fewer than eight cards in your graveyard, The Warring Triad isn't a creature.
// {T}, Mill a card: Target player adds one mana of any color. (Activate only as an instant.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_WARRING_TRIAD,
        "The Warring Triad",
        "{3}",
        &["God"],
        5,
        5,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying, Keyword::Trample, Keyword::Haste])
    // Rule 613.6: the type-changing effect (layer 4) also applies if it
    // loses its abilities.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_graveyard().you_own()),
            n: 8,
        })),
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                lose_types: vec![CardType::Creature],
                ..CharacteristicChanges::default()
            },
        },
    ))
    .with_ability(
        // Rule 605.1a: it targets, so it isn't a mana ability.
        Ability::activated(
            vec![Cost::Tap, Cost::Mill(1)],
            vec![TargetSpec::player()],
            // Rule 106.4: that player adds it, so they choose its color.
            Effect::ForEachPlayer {
                players: PlayerRef::Target(0),
                effect: Box::new(Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                })),
            },
        )
        .activate_only_as_instant()
        .with_text("{T}, Mill a card: Target player adds one mana of any color."),
    )
}
