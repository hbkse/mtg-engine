use crate::helpers::*;
use crate::ids::POUNCING_KAVU;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};

// Pouncing Kavu: Kicker {2}{R}
// First strike
// If this creature was kicked, it enters with two +1/+1 counters on it and with haste.
pub fn card() -> CardDefinition {
    let card = CardDefinition::creature(POUNCING_KAVU, "Pouncing Kavu", "{1}{R}", &["Kavu"], 1, 1)
        .with_ability(Ability::kicker("{2}{R}"))
        .with_keywords(&[Keyword::FirstStrike]);
    enters_kicked_with(
        card,
        Condition::Kicked,
        Amount::Fixed(2),
        Ability::Keyword(Keyword::Haste),
    )
}
