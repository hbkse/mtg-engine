use crate::helpers::*;
use crate::ids::SQUALL_SEED_MERCENARY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Squall, SeeD Mercenary: Rough Divide — Whenever a creature you control attacks alone, it gains double strike until end of turn.
// Whenever Squall deals combat damage to a player, return target permanent card with mana value 3 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SQUALL_SEED_MERCENARY,
        "Squall, SeeD Mercenary",
        "{2}{W}{B}",
        &["Human", "Knight", "Mercenary"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(creatures_you_control()),
            vec![],
            Effect::gain_keyword(Objects::Triggering, Keyword::DoubleStrike),
        )
        .with_text("Rough Divide — Whenever a creature you control attacks alone, it gains double strike until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .you_control()
                    .max_mana_value(3),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("Whenever Squall deals combat damage to a player, return target permanent card with mana value 3 or less from your graveyard to the battlefield."),
    )
}
