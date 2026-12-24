use crate::ids::WALL_OF_ROOTS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;

// Wall of Roots: Defender
// Put a -0/-1 counter on this creature: Add {G}. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_ROOTS,
        "Wall of Roots",
        "{1}{G}",
        &["Plant", "Wall"],
        0,
        5,
    )
    .with_keywords(&[Keyword::Defender])
    // Rule 605.1a: a mana ability with a cost that puts a counter.
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        once_per_turn: true,
        ..ActivatedAbility::new(
            vec![Cost::PutCounter {
                counter: CounterKind::power_toughness(0, -1),
                count: 1,
            }],
            vec![],
            Effect::add_mana(ManaType::Green),
        )
    }))
}
