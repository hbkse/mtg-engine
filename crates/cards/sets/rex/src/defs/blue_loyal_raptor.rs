use crate::helpers::*;
use crate::ids::BLUE_LOYAL_RAPTOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Blue, Loyal Raptor: Partner with Owen Grady, Raptor Trainer (When this creature enters, target player may put Owen into their hand from their library, then shuffle.)
// For each kind of counter on Blue, Loyal Raptor, each other Dinosaur you control enters with a counter of that kind on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLUE_LOYAL_RAPTOR,
        "Blue, Loyal Raptor",
        "{2}{G}{U}",
        &["Dinosaur"],
        5,
        4,
    )
    .legendary()
    .partner_with("Owen Grady, Raptor Trainer")
    .with_ability(Ability::Static(
        StaticAbility::EntersWithEachKindOfCounter {
            filter: ObjectFilter::permanent()
                .subtype("Dinosaur")
                .you_control()
                .other(),
        },
    ))
}
