use crate::helpers::*;
use crate::ids::OLD_GROWTH_EDUCATOR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Old-Growth Educator: Reach, vigilance
// Infusion — When this creature enters, put two +1/+1 counters on it if you gained life this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OLD_GROWTH_EDUCATOR, "Old-Growth Educator", "{2}{B}{G}", &["Treefolk", "Druid"], 4, 4)
        .with_keywords(&[Reach, Vigilance])
        .with_ability(
            Ability::when_enters(Effect::when(gained_life_this_turn(), Effect::plus_one_counters_on_self(2)))
                .with_text("Infusion — When this creature enters, put two +1/+1 counters on it if you gained life this turn."),
        )
}
