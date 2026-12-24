use crate::ids::KAMI_OF_RESTLESS_SHADOWS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kami of Restless Shadows: When this creature enters, choose one —
// • Return up to one target Ninja or Rogue creature card from your graveyard to your hand.
// • Put target creature card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAMI_OF_RESTLESS_SHADOWS,
        "Kami of Restless Shadows",
        "{4}{B}",
        &["Spirit"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .subtype("Ninja")
                            .subtype("Rogue")
                            .you_own(),
                    )
                    .optional()],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Creature)
                            .you_own(),
                    )],
                    Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::Top,
                    },
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Return up to one target Ninja or Rogue creature card from your graveyard to your hand.\n• Put target creature card from your graveyard on top of your library."),
    )
}
