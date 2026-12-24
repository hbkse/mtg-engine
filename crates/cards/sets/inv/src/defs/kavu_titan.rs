use crate::helpers::*;
use crate::ids::KAVU_TITAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};

// Kavu Titan: Kicker {2}{G}
// If this creature was kicked, it enters with three +1/+1 counters on it and with trample.
pub fn card() -> CardDefinition {
    let card = CardDefinition::creature(KAVU_TITAN, "Kavu Titan", "{1}{G}", &["Kavu"], 2, 2)
        .with_ability(Ability::kicker("{2}{G}"));
    enters_kicked_with(
        card,
        Condition::Kicked,
        Amount::Fixed(3),
        Ability::Keyword(Keyword::Trample),
    )
}
