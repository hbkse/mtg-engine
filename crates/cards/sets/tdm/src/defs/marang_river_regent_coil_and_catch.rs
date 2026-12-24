use crate::helpers::*;
use crate::ids::MARANG_RIVER_REGENT_COIL_AND_CATCH;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Marang River Regent: Flying
// When this creature enters, return up to two other target nonland permanents to their owners' hands.
// // Coil and Catch: Draw three cards, then discard a card. (Then shuffle this card into its owner's library.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARANG_RIVER_REGENT_COIL_AND_CATCH,
        "Marang River Regent",
        "{4}{U}{U}",
        &["Dragon"],
        6,
        7,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().other()).up_to(Amount::Fixed(2))],
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_text("When this creature enters, return up to two other target nonland permanents to their owners' hands."),
    )
    .with_omen(
        CardDefinition::instant(
            MARANG_RIVER_REGENT_COIL_AND_CATCH,
            "Coil and Catch",
            "{3}{U}",
        )
        .with_subtypes(&["Omen"])
        .spell(vec![], Effect::seq(vec![Effect::draw(3), discard(1)])),
    )
}
