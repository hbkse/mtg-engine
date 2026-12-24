use crate::helpers::*;
use crate::ids::TATYOVA_BENTHIC_DRUID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tatyova, Benthic Druid: Landfall — Whenever a land you control enters, you gain 1 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TATYOVA_BENTHIC_DRUID,
        "Tatyova, Benthic Druid",
        "{3}{G}{U}",
        &["Merfolk", "Druid"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::seq(vec![Effect::gain_life(1), Effect::draw(1)]),
        )
        .with_text(
            "Landfall — Whenever a land you control enters, you gain 1 life and draw a card.",
        ),
    )
}
