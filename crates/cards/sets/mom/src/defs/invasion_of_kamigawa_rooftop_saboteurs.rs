use crate::helpers::*;
use crate::ids::INVASION_OF_KAMIGAWA_ROOFTOP_SABOTEURS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invasion of Kamigawa: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, tap target artifact or creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
// // Rooftop Saboteurs: Flying
// Whenever this creature deals combat damage to a player or battle, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_KAMIGAWA_ROOFTOP_SABOTEURS,
        "Invasion of Kamigawa",
        "{3}{U}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_creature().opponent_controls())],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("When this Siege enters, tap target artifact or creature an opponent controls and put a stun counter on it."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_KAMIGAWA_ROOFTOP_SABOTEURS,
            "Rooftop Saboteurs",
            "",
            &["Moonfolk", "Ninja"],
            2,
            3,
        )
        .with_color_indicator(&[Color::Blue])
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::deals_combat_damage_to_player_or_battle(ObjectFilter::attached_self()),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever this creature deals combat damage to a player or battle, draw a card."),
        ),
    )
}
