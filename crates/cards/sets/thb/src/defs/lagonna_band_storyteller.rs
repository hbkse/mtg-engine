use crate::ids::LAGONNA_BAND_STORYTELLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lagonna-Band Storyteller: When this creature enters, you may put target enchantment card from your graveyard on top of your library. If you do, you gain life equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAGONNA_BAND_STORYTELLER,
        "Lagonna-Band Storyteller",
        "{3}{W}",
        &["Centaur", "Advisor"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Enchantment),
            )],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::Top,
                    }.named("put away"),
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Aggregate {
                            over: Objects::named("put away"),
                            what: Aggregate::TotalManaValue,
                        },
                    },
                ])),
            },
        )
        .with_text("When this creature enters, you may put target enchantment card from your graveyard on top of your library. If you do, you gain life equal to its mana value."),
    )
}
