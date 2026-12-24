use crate::helpers::*;
use crate::ids::KORLASH_HEIR_TO_BLACKBLADE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Korlash, Heir to Blackblade: Korlash's power and toughness are each equal to the number of Swamps you control.
// {1}{B}: Regenerate Korlash.
// Grandeur — Discard another card named Korlash, Heir to Blackblade: Search your library for up to two Swamp cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    let swamps = || count(ObjectFilter::permanent().subtype("Swamp").you_control());
    CardDefinition::creature(
        KORLASH_HEIR_TO_BLACKBLADE,
        "Korlash, Heir to Blackblade",
        "{2}{B}{B}",
        &["Zombie", "Warrior"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: swamps(),
            toughness: swamps(),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{B}: Regenerate Korlash."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().named("Korlash, Heir to Blackblade"),
            )],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Swamp"),
                2,
                CardDestination::BattlefieldTapped,
            ),
        )
        .with_text("Grandeur — Discard another card named Korlash, Heir to Blackblade: Search your library for up to two Swamp cards, put them onto the battlefield tapped, then shuffle."),
    )
}
