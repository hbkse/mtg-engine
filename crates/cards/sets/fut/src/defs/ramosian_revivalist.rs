use crate::helpers::*;
use crate::ids::RAMOSIAN_REVIVALIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ramosian Revivalist: {6}, {T}: Return target Rebel permanent card with mana value 5 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMOSIAN_REVIVALIST,
        "Ramosian Revivalist",
        "{3}{W}",
        &["Human", "Rebel", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{6}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .subtype("Rebel")
                    .any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                        CardType::Land,
                        CardType::Planeswalker,
                        CardType::Battle,
                    ])
                    .max_mana_value(5),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: true,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("{6}, {T}: Return target Rebel permanent card with mana value 5 or less from your graveyard to the battlefield."),
    )
}
