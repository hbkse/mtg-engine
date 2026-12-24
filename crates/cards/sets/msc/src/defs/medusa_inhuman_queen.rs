use crate::helpers::*;
use crate::ids::MEDUSA_INHUMAN_QUEEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Medusa, Inhuman Queen: Reach, vigilance
// Whenever a player casts a noncreature spell, put a +1/+1 counter on Medusa.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MEDUSA_INHUMAN_QUEEN,
        "Medusa, Inhuman Queen",
        "{2}{G}",
        &["Inhuman", "Noble", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, noncreature_spell()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a player casts a noncreature spell, put a +1/+1 counter on Medusa."),
    )
}
