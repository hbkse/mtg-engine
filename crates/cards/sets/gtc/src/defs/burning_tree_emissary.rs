use crate::ids::BURNING_TREE_EMISSARY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType::*;

// Burning-Tree Emissary: When this creature enters, add {R}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURNING_TREE_EMISSARY,
        "Burning-Tree Emissary",
        "{R/G}{R/G}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Red, Green]),
            restriction: None,
            rider: None,
            persistent: false,
        })
        .with_text("When this creature enters, add {R}{G}."),
    )
}
