use crate::helpers::*;
use crate::ids::IGNITION_TEAM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;

// Ignition Team: This creature enters with X +1/+1 counters on it, where X is the number of tapped lands on the battlefield.
// {2}{R}, Remove a +1/+1 counter from this creature: Target land becomes a 4/4 red Elemental creature until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IGNITION_TEAM,
        "Ignition Team",
        "{5}{R}{R}",
        &["Goblin", "Warrior"],
        0,
        0,
    )
    .with_ability(enters_with_plus_one_counters(count(land().tapped(true))))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), remove_plus_one_counter()],
            vec![target_land()],
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: strings(&["Elemental"]),
                    set_colors: Some(vec![Color::Red]),
                    set_base_pt: Some((4, 4)),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{2}{R}, Remove a +1/+1 counter from this creature: Target land becomes a 4/4 red Elemental creature until end of turn. It's still a land."),
    )
}
