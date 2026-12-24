use crate::helpers::*;
use crate::ids::SERPENT_OF_THE_ENDLESS_SEA;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Serpent of the Endless Sea: Serpent of the Endless Sea's power and toughness are each equal to the number of Islands you control.
// This creature can't attack unless defending player controls an Island.
pub fn card() -> CardDefinition {
    let islands = || count(ObjectFilter::permanent().subtype("Island").you_control());
    CardDefinition::creature(
        SERPENT_OF_THE_ENDLESS_SEA,
        "Serpent of the Endless Sea",
        "{4}{U}",
        &["Serpent"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: islands(),
            toughness: islands(),
        },
    ))
    // Rule 508.1c.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(
            ObjectFilter::permanent().subtype("Island"),
        ),
    }))
}
