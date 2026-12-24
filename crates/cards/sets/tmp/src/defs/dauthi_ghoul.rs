use crate::ids::DAUTHI_GHOUL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Dauthi Ghoul: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Whenever a creature with shadow dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUTHI_GHOUL,
        "Dauthi Ghoul",
        "{1}{B}",
        &["Dauthi", "Zombie"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().with_keyword(Keyword::Shadow)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a creature with shadow dies, put a +1/+1 counter on this creature."),
    )
}
