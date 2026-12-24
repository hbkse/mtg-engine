use crate::helpers::*;
use crate::ids::CETAVOLVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};

// Cetavolver: Kicker {1}{R} and/or {G} (You may pay an additional {1}{R} and/or {G} as you cast this spell.)
// If this creature was kicked with its {1}{R} kicker, it enters with two +1/+1 counters on it and with first strike.
// If this creature was kicked with its {G} kicker, it enters with a +1/+1 counter on it and with trample.
pub fn card() -> CardDefinition {
    let card = CardDefinition::creature(CETAVOLVER, "Cetavolver", "{1}{U}", &["Volver"], 1, 1)
        .with_ability(Ability::kicker("{1}{R}"))
        .with_ability(Ability::kicker("{G}"));
    // Rule 702.33f: each is linked to its own kicker.
    let card = enters_kicked_with(
        card,
        Condition::KickedWith(0),
        Amount::Fixed(2),
        Ability::Keyword(Keyword::FirstStrike),
    );
    enters_kicked_with(
        card,
        Condition::KickedWith(1),
        Amount::Fixed(1),
        Ability::Keyword(Keyword::Trample),
    )
}
