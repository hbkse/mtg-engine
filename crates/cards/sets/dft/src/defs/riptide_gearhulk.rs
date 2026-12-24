use crate::helpers::*;
use crate::ids::RIPTIDE_GEARHULK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Riptide Gearhulk: Double strike
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// When this creature enters, for each opponent, put up to one target nonland permanent that player controls into its owner's library third from the top.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIPTIDE_GEARHULK,
        "Riptide Gearhulk",
        "{1}{W}{W}{U}{U}",
        &["Construct"],
        2,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls()).one_per_controller()],
            Effect::PutIntoLibrary {
                what: Objects::EachTarget,
                position: LibraryPosition::NthFromTop(3),
            },
        )
        .with_text("When this creature enters, for each opponent, put up to one target nonland permanent that player controls into its owner's library third from the top."),
    )
}
