use crate::helpers::*;
use crate::ids::DEEKAH_FRACTAL_THEORIST;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deekah, Fractal Theorist: Magecraft — Whenever you cast or copy an instant or sorcery spell, create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is that spell's mana value.
// {3}{U}: Target creature token can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEKAH_FRACTAL_THEORIST,
        "Deekah, Fractal Theorist",
        "{4}{U}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            magecraft(),
            vec![],
            // Rule 202.3e: with its X; 608.2h: as it last existed on the stack.
            fractal_with_counters(Amount::Quantity {
                of: Objects::Triggering,
                what: Quantity::ManaValue,
            }),
        )
        .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is that spell's mana value."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![TargetSpec::object(ObjectFilter::creature().token(true))],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{3}{U}: Target creature token can't be blocked this turn."),
    )
}
