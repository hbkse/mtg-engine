use crate::helpers::*;
use crate::ids::ASH_PARTY_CRASHER;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Ash, Party Crasher: Haste
// Celebration — Whenever Ash attacks, if two or more nonland permanents entered the battlefield under your control this turn, put a +1/+1 counter on Ash.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASH_PARTY_CRASHER,
        "Ash, Party Crasher",
        "{R}{W}",
        &["Human", "Peasant"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            celebration(),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text("Celebration — Whenever Ash attacks, if two or more nonland permanents entered the battlefield under your control this turn, put a +1/+1 counter on Ash."),
    )
}
