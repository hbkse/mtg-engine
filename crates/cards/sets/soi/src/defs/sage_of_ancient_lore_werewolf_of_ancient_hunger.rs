use crate::helpers::*;
use crate::ids::SAGE_OF_ANCIENT_LORE_WEREWOLF_OF_ANCIENT_HUNGER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sage of Ancient Lore: Sage of Ancient Lore's power and toughness are each equal to the number of cards in your hand.
// When this creature enters, draw a card.
// At the beginning of each upkeep, if no spells were cast last turn, transform this creature.
// // Werewolf of Ancient Hunger: Vigilance, trample
// Werewolf of Ancient Hunger's power and toughness are each equal to the total number of cards in all players' hands.
// At the beginning of each upkeep, if a player cast two or more spells last turn, transform this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAGE_OF_ANCIENT_LORE_WEREWOLF_OF_ANCIENT_HUNGER,
        "Sage of Ancient Lore",
        "{4}{G}",
        &["Human", "Shaman", "Werewolf"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(ObjectFilter::card_in_hand().you_own()),
            toughness: count(ObjectFilter::card_in_hand().you_own()),
        },
    ))
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
    .with_ability(werewolf_transform_front())
    .with_back_face(
        CardDefinition::creature(
            SAGE_OF_ANCIENT_LORE_WEREWOLF_OF_ANCIENT_HUNGER,
            "Werewolf of Ancient Hunger",
            "",
            &["Werewolf"],
            0,
            0,
        )
        .star_pt(true, true)
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: count(ObjectFilter::card_in_hand().for_any_player()),
                toughness: count(ObjectFilter::card_in_hand().for_any_player()),
            },
        ))
        .with_ability(werewolf_transform_back()),
    )
}
