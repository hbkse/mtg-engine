use crate::ids::TAUREAN_MAULER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Taurean Mauler: Changeling. Whenever an opponent casts a spell, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAUREAN_MAULER,
        "Taurean Mauler",
        "{2}{R}",
        &["Shapeshifter"],
        2,
        2,
    )
    .with_keywords(&[Changeling])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::plus_one_counters_on_self(1)),
            },
        )
        .with_text(
            "Whenever an opponent casts a spell, you may put a +1/+1 counter on this creature.",
        ),
    )
}
