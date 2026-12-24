use crate::helpers::*;
use crate::ids::AERIAL_DOOMBOT;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Aerial Doombot: Flying
// Power-up — {5}{U}: Put three +1/+1 counters on this creature. (Activate each power-up ability only once. Reduce the cost by its mana cost if it entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AERIAL_DOOMBOT,
        "Aerial Doombot",
        "{U}",
        &["Robot", "Villain"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flying])
    .with_ability(
        Ability::power_up(
            vec![mana("{5}{U}")],
            vec![],
            Effect::plus_one_counters_on_self(3),
        )
        .with_text("Power-up — {5}{U}: Put three +1/+1 counters on this creature."),
    )
}
