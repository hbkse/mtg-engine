use crate::helpers::*;
use crate::ids::TENDER_WILDGUIDE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Tender Wildguide: Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// {T}: Add one mana of any color.
// {T}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TENDER_WILDGUIDE,
        "Tender Wildguide",
        "{1}{G}",
        &["Possum", "Druid"],
        2,
        2,
    )
    .offspring("{2}")
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], plus_one_counter_on(Objects::This))
            .with_text("{T}: Put a +1/+1 counter on this creature."),
    )
}
