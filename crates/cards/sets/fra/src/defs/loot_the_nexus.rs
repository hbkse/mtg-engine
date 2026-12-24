use crate::ids::LOOT_THE_NEXUS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Loot, the Nexus: {T}: Choose a color. Add one mana of that color for each different power among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOOT_THE_NEXUS,
        "Loot, the Nexus",
        "{2}{G}",
        &["Beast", "Noble"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::Activated(ActivatedAbility {
        // Rule 605.1a: no target, and it could add mana.
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![
                    ManaType::White,
                    ManaType::Blue,
                    ManaType::Black,
                    ManaType::Red,
                    ManaType::Green,
                ],
                count: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature().you_control()),
                    what: Aggregate::DistinctPowers,
                },
            }),
        )
    }))
}
