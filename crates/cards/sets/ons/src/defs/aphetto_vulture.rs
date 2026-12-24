use crate::helpers::*;
use crate::ids::APHETTO_VULTURE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aphetto Vulture: Flying
// When this creature dies, you may put target Zombie card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APHETTO_VULTURE,
        "Aphetto Vulture",
        "{4}{B}{B}",
        &["Zombie", "Bird"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .subtype("Zombie"),
            )],
            may(Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            }),
        )
        .with_text("When this creature dies, you may put target Zombie card from your graveyard on top of your library."),
    )
}
