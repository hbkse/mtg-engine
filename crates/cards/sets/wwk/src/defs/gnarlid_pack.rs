use crate::helpers::*;
use crate::ids::GNARLID_PACK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Gnarlid Pack: Multikicker {1}{G} (You may pay an additional {1}{G} any number of times as you cast this spell.)
// This creature enters with a +1/+1 counter on it for each time it was kicked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GNARLID_PACK, "Gnarlid Pack", "{1}{G}", &["Beast"], 2, 2)
        .with_ability(Ability::multikicker("{1}{G}"))
        .with_ability(enters_with_plus_one_counter_per_kick())
}
