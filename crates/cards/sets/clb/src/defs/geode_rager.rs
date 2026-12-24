use crate::helpers::landfall;
use crate::ids::GEODE_RAGER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Geode Rager: First strike
// Landfall — Whenever a land you control enters, goad each creature target player controls. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEODE_RAGER,
        "Geode Rager",
        "{4}{R}{R}",
        &["Elemental"],
        4,
        3,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![TargetSpec::player()],
            Effect::goad(Objects::Matching(
                ObjectFilter::creature().controlled_by_target(0),
            )),
        )
        .with_text("Landfall — Whenever a land you control enters, goad each creature target player controls."),
    )
}
