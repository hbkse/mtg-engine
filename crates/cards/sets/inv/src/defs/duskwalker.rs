use crate::helpers::*;
use crate::ids::DUSKWALKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};

// Duskwalker: Kicker {3}{B}
// If this creature was kicked, it enters with two +1/+1 counters on it and with fear.
pub fn card() -> CardDefinition {
    let card =
        CardDefinition::creature(DUSKWALKER, "Duskwalker", "{B}", &["Human", "Minion"], 1, 1)
            .with_ability(Ability::kicker("{3}{B}"));
    enters_kicked_with(
        card,
        Condition::Kicked,
        Amount::Fixed(2),
        Ability::Keyword(Keyword::Fear),
    )
}
