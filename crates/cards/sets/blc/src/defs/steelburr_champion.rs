use crate::helpers::*;
use crate::ids::STEELBURR_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Steelburr Champion: Offspring {1}{W} (You may pay an additional {1}{W} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// Vigilance
// Whenever an opponent casts a noncreature spell, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STEELBURR_CHAMPION,
        "Steelburr Champion",
        "{2}{W}",
        &["Mouse", "Soldier"],
        1,
        1,
    )
    .offspring("{1}{W}")
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, noncreature_spell()),
            vec![],
            plus_counter(Objects::This),
        )
        .with_text(
            "Whenever an opponent casts a noncreature spell, put a +1/+1 counter on this creature.",
        ),
    )
}
