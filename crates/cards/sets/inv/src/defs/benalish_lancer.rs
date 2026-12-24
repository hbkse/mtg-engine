use crate::helpers::*;
use crate::ids::BENALISH_LANCER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};

// Benalish Lancer: Kicker {2}{W}
// If this creature was kicked, it enters with two +1/+1 counters on it and with first strike.
pub fn card() -> CardDefinition {
    let card = CardDefinition::creature(
        BENALISH_LANCER,
        "Benalish Lancer",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{2}{W}"));
    enters_kicked_with(
        card,
        Condition::Kicked,
        Amount::Fixed(2),
        Ability::Keyword(Keyword::FirstStrike),
    )
}
