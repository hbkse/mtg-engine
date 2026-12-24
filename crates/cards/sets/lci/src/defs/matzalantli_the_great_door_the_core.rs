use crate::helpers::*;
use crate::ids::MATZALANTLI_THE_GREAT_DOOR_THE_CORE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::target::FilterZone;

// Matzalantli, the Great Door: {T}: Draw a card, then discard a card.
// {4}, {T}: Transform Matzalantli. Activate only if there are four or more permanent types among cards in your graveyard. (Artifact, battle, creature, enchantment, land, and planeswalker are permanent types.)
// // The Core: (Transforms from Matzalantli.)
// Fathomless descent — {T}: Add X mana of any one color, where X is the number of permanent cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        MATZALANTLI_THE_GREAT_DOOR_THE_CORE,
        "Matzalantli, the Great Door",
        "{3}",
    )
    .legendary()
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], loot())
            .with_text("{T}: Draw a card, then discard a card."),
    )
    // Rule 110.4: the six permanent types.
    .with_ability(
        activated(
            vec![mana("{4}"), Cost::Tap],
            vec![],
            Effect::Transform(Objects::This),
            false,
            false,
            Some(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        mtg_engine_core::target::ObjectFilter::card_in_graveyard().you_control(),
                    ),
                    what: Aggregate::DistinctPermanentTypes,
                },
                n: 4,
            }),
        )
        .with_text("{4}, {T}: Transform Matzalantli. Activate only if there are four or more permanent types among cards in your graveyard."),
    )
    .with_back_face(
        CardDefinition::land(MATZALANTLI_THE_GREAT_DOOR_THE_CORE, "The Core")
            .legendary()
            // Fathomless descent (an ability word): permanent cards in your
            // graveyard now.
            .with_ability(tap_mana_ability(Effect::ProduceMana {
                mana: ManaProduce::ChoiceCounted {
                    options: all_colors(),
                    count: count(permanent_card(FilterZone::Graveyard).you_control()),
                },
                restriction: None,
                rider: None,
                persistent: false,
            })),
    )
}
