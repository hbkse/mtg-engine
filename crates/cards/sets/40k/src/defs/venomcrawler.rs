use crate::helpers::*;
use crate::ids::VENOMCRAWLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Venomcrawler: Lifelink
// Devourer of Souls — Whenever another creature dies, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VENOMCRAWLER, "Venomcrawler", "{3}{B}", &["Demon"], 2, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().other()),
                vec![],
                plus_one(Objects::This, 1),
            )
            .with_text("Devourer of Souls — Whenever another creature dies, put a +1/+1 counter on this creature."),
        )
}
