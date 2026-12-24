use crate::ids::LUMBERKNOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lumberknot: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// Whenever a creature dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LUMBERKNOT, "Lumberknot", "{2}{G}{G}", &["Treefolk"], 1, 1)
        .with_keywords(&[Keyword::Hexproof])
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature()),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Whenever a creature dies, put a +1/+1 counter on this creature."),
        )
}
