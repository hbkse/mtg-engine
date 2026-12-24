use crate::helpers::*;
use crate::ids::GOLGARI_FINDBROKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Golgari Findbroker: When this creature enters, return target permanent card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLGARI_FINDBROKER,
        "Golgari Findbroker",
        "{B}{B}{G}{G}",
        &["Elf", "Shaman"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard).you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target permanent card from your graveyard to your hand."),
    )
}
