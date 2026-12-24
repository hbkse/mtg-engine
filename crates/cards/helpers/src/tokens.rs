//! Builders several token definitions share (the token store,
//! `mtg-engine-card-tokens`, has one file per token); a card file reaches
//! them as `crate::tokens::...`.

use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{Color, ManaType};

/// A creature token with these characteristics.
pub fn creature(
    name: &str,
    colors: &[Color],
    subtypes: &[&str],
    power: i32,
    toughness: i32,
) -> CardDefinition {
    CardDefinition::creature_token(name, colors, subtypes, power, toughness)
}

/// A mana ability with these costs (rule 605.1a).
pub fn mana_ability(costs: Vec<Cost>, produce: ManaProduce) -> Ability {
    Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(costs, vec![], Effect::produce(produce))
    })
}

/// "{T}, Sacrifice this token: Add N mana of any one color."
pub fn sacrifice_for_mana(count: u32) -> Ability {
    mana_ability(
        vec![Cost::Tap, Cost::SacrificeThis],
        ManaProduce::Choice {
            options: ManaType::ALL[..5].to_vec(),
            count,
        },
    )
}
