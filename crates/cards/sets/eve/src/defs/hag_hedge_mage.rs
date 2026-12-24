use crate::helpers::*;
use crate::ids::HAG_HEDGE_MAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hag Hedge-Mage: When this creature enters, if you control two or more Swamps, you may have target player discard a card.
// When this creature enters, if you control two or more Forests, you may put target card from your graveyard on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAG_HEDGE_MAGE,
        "Hag Hedge-Mage",
        "{2}{B/G}",
        &["Hag", "Shaman"],
        2,
        2,
    )
    .with_ability(
        // Rule 603.4: an intervening "if"; the target is required, the
        // effect is chosen on resolution.
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(ObjectFilter::permanent().with_type(CardType::Land).subtype("Swamp"), 2),
            vec![TargetSpec::player()],
            Effect::Optional {
                effect: Box::new(discard_for(1, PlayerRef::Target(0))),
            },
        )
        .with_text("When this creature enters, if you control two or more Swamps, you may have target player discard a card."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            control_at_least(ObjectFilter::permanent().with_type(CardType::Land).subtype("Forest"), 2),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_control(),
            )],
            Effect::Optional {
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                }),
            },
        )
        .with_text("When this creature enters, if you control two or more Forests, you may put target card from your graveyard on top of your library."),
    )
}
