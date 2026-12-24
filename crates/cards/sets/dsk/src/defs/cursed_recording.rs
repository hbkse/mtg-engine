use crate::helpers::*;
use crate::ids::CURSED_RECORDING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::state::DelayedAt;

// Cursed Recording: Whenever you cast an instant or sorcery spell, put a time counter on this artifact. Then if there are seven or more time counters on it, remove those counters and it deals 20 damage to you.
// {T}: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    let time_counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("time")),
    };
    CardDefinition::artifact(CURSED_RECORDING, "Cursed Recording", "{2}{R}{R}")
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, named("time"), 1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: time_counters(),
                            n: 7,
                        },
                        Effect::seq(vec![
                            Effect::RemoveCounters {
                                from: Objects::This,
                                counter: named("time"),
                                count: time_counters(),
                            },
                            Effect::DealDamage {
                                from: Objects::This,
                                to: DamageTo::Players(PlayerRef::Controller),
                                amount: Amount::Fixed(20),
                            },
                        ]),
                    ),
                ]),
            )
            .with_text("Whenever you cast an instant or sorcery spell, put a time counter on this artifact. Then if there are seven or more time counters on it, remove those counters and it deals 20 damage to you."),
        )
        .with_ability(
            // Rule 603.7b: a delayed trigger that ends with the turn.
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::Delayed {
                    at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
                    effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                    targets: vec![],
                    this_turn: true,
                },
            )
            .with_text("{T}: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy."),
        )
}
