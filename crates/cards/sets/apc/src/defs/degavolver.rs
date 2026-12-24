use crate::helpers::*;
use crate::ids::DEGAVOLVER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Degavolver: Kicker {1}{B} and/or {R} (You may pay an additional {1}{B} and/or {R} as you cast this spell.)
// If this creature was kicked with its {1}{B} kicker, it enters with two +1/+1 counters on it and with "Pay 3 life: Regenerate this creature."
// If this creature was kicked with its {R} kicker, it enters with a +1/+1 counter on it and with first strike.
pub fn card() -> CardDefinition {
    let card = CardDefinition::creature(DEGAVOLVER, "Degavolver", "{1}{W}", &["Volver"], 1, 1)
        .with_ability(Ability::kicker("{1}{B}"))
        .with_ability(Ability::kicker("{R}"));
    // Rule 702.33f: each is linked to its own kicker.
    let card = enters_kicked_with(
        card,
        Condition::KickedWith(0),
        Amount::Fixed(2),
        Ability::activated(
            vec![Cost::PayLife(3)],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Pay 3 life: Regenerate this creature."),
    );
    enters_kicked_with(
        card,
        Condition::KickedWith(1),
        Amount::Fixed(1),
        Ability::Keyword(Keyword::FirstStrike),
    )
}
