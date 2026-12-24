use crate::helpers::*;
use crate::ids::VOLCANIC_VILLAIN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Volcanic Villain: Haste
// Power-up — {5}{R}: Put two +1/+1 counters on this creature. (Activate each power-up ability only once. Reduce the cost by its mana cost if it entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLCANIC_VILLAIN,
        "Volcanic Villain",
        "{2}{R}",
        &["Elemental", "Villain"],
        3,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::power_up(
            vec![Cost::Mana(cost("{5}{R}"))],
            vec![],
            Effect::plus_one_counters_on_self(2),
        )
        .with_text("Power-up — {5}{R}: Put two +1/+1 counters on this creature."),
    )
}
