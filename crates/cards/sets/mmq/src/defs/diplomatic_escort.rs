use crate::helpers::*;
use crate::ids::DIPLOMATIC_ESCORT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Diplomatic Escort: {U}, {T}, Discard a card: Counter target spell or ability that targets a creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIPLOMATIC_ESCORT,
        "Diplomatic Escort",
        "{1}{U}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::spell_or_ability_that_targets(
                Some(ObjectFilter::creature()),
                None,
            )],
            Effect::counter(0),
        )
        .with_text(
            "{U}, {T}, Discard a card: Counter target spell or ability that targets a creature.",
        ),
    )
}
