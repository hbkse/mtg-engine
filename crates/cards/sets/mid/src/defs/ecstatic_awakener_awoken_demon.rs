use crate::helpers::*;
use crate::ids::ECSTATIC_AWAKENER_AWOKEN_DEMON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;

// Ecstatic Awakener: {2}{B}, Sacrifice another creature: Draw a card, then transform this creature. Activate only once each turn.
// // Awoken Demon:
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ECSTATIC_AWAKENER_AWOKEN_DEMON,
        "Ecstatic Awakener",
        "{B}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::SacrificeMatching(creatures_you_control().other())],
            vec![],
            Effect::seq(vec![Effect::draw(1), Effect::Transform(Objects::This)]),
        )
        .activate_only_once_each_turn()
        .with_text("{2}{B}, Sacrifice another creature: Draw a card, then transform this creature. Activate only once each turn."),
    )
    .with_back_face(
        CardDefinition::creature(
            ECSTATIC_AWAKENER_AWOKEN_DEMON,
            "Awoken Demon",
            "",
            &["Demon"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Black]),
    )
}
