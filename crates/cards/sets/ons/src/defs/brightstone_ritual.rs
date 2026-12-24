use crate::helpers::*;
use crate::ids::BRIGHTSTONE_RITUAL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Brightstone Ritual: Add {R} for each Goblin on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BRIGHTSTONE_RITUAL, "Brightstone Ritual", "{R}").spell(
        vec![],
        Effect::produce(ManaProduce::Per {
            mana: ManaType::Red,
            filter: of_type("Goblin"),
        }),
    )
}
