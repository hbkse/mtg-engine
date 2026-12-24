use crate::helpers::*;
use crate::ids::WAYFARING_TEMPLE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wayfaring Temple: Wayfaring Temple's power and toughness are each equal to the number of creatures you control.
// Whenever this creature deals combat damage to a player, populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAYFARING_TEMPLE,
        "Wayfaring Temple",
        "{1}{G}{W}",
        &["Elemental"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: count(creatures_you_control()),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::populate(),
        )
        .with_text("Whenever this creature deals combat damage to a player, populate."),
    )
}
