use crate::helpers::*;
use crate::ids::SUNDERING_ARCHAIC;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sundering Archaic: Converge — When this creature enters, exile target nonland permanent an opponent controls with mana value less than or equal to the number of colors of mana spent to cast this creature.
// {2}: Put target card from a graveyard on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUNDERING_ARCHAIC, "Sundering Archaic", "{6}", &["Avatar"], 3, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .not_type(Land)
                        .opponent_controls()
                        .max_mana_value_amount(colors_spent()),
                )],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("Converge — When this creature enters, exile target nonland permanent an opponent controls with mana value less than or equal to the number of colors of mana spent to cast this creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Bottom,
                },
            )
            .with_text("{2}: Put target card from a graveyard on the bottom of its owner's library."),
        )
}
