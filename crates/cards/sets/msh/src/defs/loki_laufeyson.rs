use crate::helpers::*;
use crate::ids::LOKI_LAUFEYSON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::state::DelayedAt;

// Loki Laufeyson: {1}, {T}: When you next cast an instant or sorcery spell with mana value less than or equal to Loki's power this turn, copy that spell. You may choose new targets for the copy.
// Power-up — {4}{R}: Put two +1/+1 counters on Loki. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOKI_LAUFEYSON,
        "Loki Laufeyson",
        "{1}{R}",
        &["God", "Sorcerer", "Villain"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        // Rule 603.7: a delayed triggered ability, ending this turn (603.7b).
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::Delayed {
                at: DelayedAt::YouNextCast(instant_or_sorcery_spell().max_mana_value_amount(
                    Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                )),
                effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                targets: vec![],
                this_turn: true,
            },
        )
        .with_text("{1}, {T}: When you next cast an instant or sorcery spell with mana value less than or equal to Loki's power this turn, copy that spell. You may choose new targets for the copy."),
    )
    .with_ability(
        Ability::power_up(
            vec![Cost::Mana(cost("{4}{R}"))],
            vec![],
            Effect::plus_one_counters_on_self(2),
        )
        .with_text("Power-up — {4}{R}: Put two +1/+1 counters on Loki."),
    )
}
