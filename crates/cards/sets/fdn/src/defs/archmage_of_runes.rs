use crate::helpers::*;
use crate::ids::ARCHMAGE_OF_RUNES;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Archmage of Runes: Instant and sorcery spells you cast cost {1} less to cast. Whenever you cast an instant or sorcery spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHMAGE_OF_RUNES,
        "Archmage of Runes",
        "{3}{U}{U}",
        &["Giant", "Wizard"],
        3,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().any_type(&[Instant, Sorcery]),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(instant_or_sorcery_spell()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast an instant or sorcery spell, draw a card."),
    )
}
