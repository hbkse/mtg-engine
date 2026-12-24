use crate::helpers::*;
use crate::ids::SIDAR_JABARI_OF_ZHALFIR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sidar Jabari of Zhalfir: Eminence — Whenever you attack with one or more Knights, if Sidar Jabari is in the command zone or on the battlefield, draw a card, then discard a card.
// Flying, first strike
// Whenever Sidar Jabari deals combat damage to a player, return target Knight creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIDAR_JABARI_OF_ZHALFIR,
        "Sidar Jabari of Zhalfir",
        "{1}{W}{U}{B}",
        &["Human", "Knight"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::eminence(
            Trigger::attack_with(Who::You, ObjectFilter::permanent().subtype("Knight"), 1),
            vec![],
            loot(),
        )
        .with_text("Eminence — Whenever you attack with one or more Knights, if Sidar Jabari is in the command zone or on the battlefield, draw a card, then discard a card."),
    )
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().subtype("Knight"),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("Whenever Sidar Jabari deals combat damage to a player, return target Knight creature card from your graveyard to the battlefield."),
    )
}
