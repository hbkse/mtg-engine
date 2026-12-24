use crate::helpers::*;
use crate::ids::ATZOCAN_SEER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Atzocan Seer: {T}: Add one mana of any color.
// Sacrifice this creature: Return target Dinosaur card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATZOCAN_SEER,
        "Atzocan Seer",
        "{1}{G}{W}",
        &["Human", "Druid"],
        2,
        3,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().subtype("Dinosaur"),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Sacrifice this creature: Return target Dinosaur card from your graveyard to your hand."),
    )
}
