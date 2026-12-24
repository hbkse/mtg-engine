use crate::helpers::*;
use crate::ids::DARK_DEPTHS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Dark Depths: Dark Depths enters with ten ice counters on it.
// {3}: Remove an ice counter from Dark Depths.
// When Dark Depths has no ice counters on it, sacrifice it. If you do, create Marit Lage, a legendary 20/20 black Avatar creature token with flying and indestructible.
pub fn card() -> CardDefinition {
    let ice = || CounterKind::Named("ice".into());
    CardDefinition::land(DARK_DEPTHS, "Dark Depths")
        .legendary()
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: ice(),
            count: Amount::Fixed(10),
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: ice(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("{3}: Remove an ice counter from Dark Depths."),
        )
        .with_ability(
            // Rule 603.8: a state trigger.
            Ability::triggered(
                Trigger::State(Condition::Not(Box::new(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().with_counter(ice()),
                }))),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::when(
                        Condition::YouSacrificedThisWay,
                        Effect::create_tokens(token("uma", token_ids::MARIT_LAGE), 1),
                    ),
                ]),
            )
            .with_text("When Dark Depths has no ice counters on it, sacrifice it. If you do, create Marit Lage, a legendary 20/20 black Avatar creature token with flying and indestructible."),
        )
}
