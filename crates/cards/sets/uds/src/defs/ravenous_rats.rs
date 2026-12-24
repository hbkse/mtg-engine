use crate::helpers::*;
use crate::ids::RAVENOUS_RATS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Ravenous Rats: When this creature enters, target opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAVENOUS_RATS, "Ravenous Rats", "{1}{B}", &["Rat"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .with_text("When this creature enters, target opponent discards a card."),
    )
}
