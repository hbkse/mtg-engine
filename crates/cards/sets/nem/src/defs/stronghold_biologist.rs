use crate::helpers::*;
use crate::ids::STRONGHOLD_BIOLOGIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stronghold Biologist: {U}{U}, {T}, Discard a card: Counter target creature spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRONGHOLD_BIOLOGIST,
        "Stronghold Biologist",
        "{2}{U}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}{U}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::object(
                ObjectFilter::spell().with_type(mtg_engine_core::card::CardType::Creature),
            )],
            Effect::counter(0),
        )
        .with_text("{U}{U}, {T}, Discard a card: Counter target creature spell."),
    )
}
