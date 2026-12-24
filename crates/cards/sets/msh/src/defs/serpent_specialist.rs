use crate::helpers::*;
use crate::ids::SERPENT_SPECIALIST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Serpent Specialist: Deathtouch
// Power-up — {3}{G}: Put two +1/+1 counters on this creature. (Activate each power-up ability only once. Reduce the cost by its mana cost if it entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERPENT_SPECIALIST,
        "Serpent Specialist",
        "{G}",
        &["Human", "Snake", "Villain"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::power_up(
            vec![mana("{3}{G}")],
            vec![],
            Effect::plus_one_counters_on_self(2),
        )
        .with_text("Power-up — {3}{G}: Put two +1/+1 counters on this creature."),
    )
}
