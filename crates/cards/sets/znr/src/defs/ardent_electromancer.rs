use crate::helpers::*;
use crate::ids::ARDENT_ELECTROMANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Ardent Electromancer: When this creature enters, add {R} for each creature in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARDENT_ELECTROMANCER,
        "Ardent Electromancer",
        "{2}{R}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::produce(ManaProduce::ChoiceCounted {
            options: vec![ManaType::Red],
            count: party_size(),
        }))
        .with_text("When this creature enters, add {R} for each creature in your party."),
    )
}
