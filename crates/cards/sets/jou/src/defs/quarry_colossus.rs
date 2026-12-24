use crate::helpers::*;
use crate::ids::QUARRY_COLOSSUS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quarry Colossus: When this creature enters, put target creature into its owner's library just beneath the top X cards of that library, where X is the number of Plains you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUARRY_COLOSSUS, "Quarry Colossus", "{5}{W}{W}", &["Giant"], 5, 6)
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![TargetSpec::creature()], Effect::PutIntoLibrary {
                what: Objects::Target(0),
                // Rule 401.7: the (X+1)th from the top, or the bottom of a
                // library with fewer cards; X is found as it resolves.
                position: LibraryPosition::NthFromTopAmount(Amount::Plus(
                    Box::new(count(ObjectFilter::permanent().subtype("Plains").you_control())),
                    1,
                )),
            })
            .with_text("When this creature enters, put target creature into its owner's library just beneath the top X cards of that library, where X is the number of Plains you control."),
        )
}
