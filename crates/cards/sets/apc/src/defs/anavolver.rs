use crate::helpers::*;
use crate::ids::ANAVOLVER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Anavolver: Kicker {1}{U} and/or {B} (You may pay an additional {1}{U} and/or {B} as you cast this spell.)
// If this creature was kicked with its {1}{U} kicker, it enters with two +1/+1 counters on it and with flying.
// If this creature was kicked with its {B} kicker, it enters with a +1/+1 counter on it and with "Pay 3 life: Regenerate this creature."
pub fn card() -> CardDefinition {
    let card = CardDefinition::creature(ANAVOLVER, "Anavolver", "{3}{G}", &["Volver"], 3, 3)
        .with_ability(Ability::kicker("{1}{U}"))
        .with_ability(Ability::kicker("{B}"));
    // Rule 702.33f: each is linked to its own kicker.
    let card = enters_kicked_with(
        card,
        Condition::KickedWith(0),
        Amount::Fixed(2),
        Ability::Keyword(Keyword::Flying),
    );
    enters_kicked_with(
        card,
        Condition::KickedWith(1),
        Amount::Fixed(1),
        Ability::activated(
            vec![Cost::PayLife(3)],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Pay 3 life: Regenerate this creature."),
    )
}
