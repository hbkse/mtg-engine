use crate::helpers::*;
use crate::ids::UNDERCOVER_SKRULL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition};
use mtg_engine_core::target::ObjectFilter;

// Undercover Skrull: As long as there are two or more creature cards in your graveyard, this creature gets +2/+2 and is all creature types.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    let two_creature_cards = || Condition::AmountAtLeast {
        amount: count(creature_card_in_your_graveyard()),
        n: 2,
    };
    CardDefinition::creature(
        UNDERCOVER_SKRULL,
        "Undercover Skrull",
        "{1}{G}",
        &["Skrull", "Shapeshifter", "Villain"],
        1,
        1,
    )
    .with_ability(Ability::as_long_as(
        two_creature_cards(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    // Rule 205.3m: "all creature types".
    .with_ability(Ability::as_long_as(
        two_creature_cards(),
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                all_creature_types: true,
                ..Default::default()
            },
        },
    ))
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
