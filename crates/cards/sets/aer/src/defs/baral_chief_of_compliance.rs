use crate::helpers::*;
use crate::ids::BARAL_CHIEF_OF_COMPLIANCE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::{Instant, Sorcery};
use mtg_engine_core::target::ObjectFilter;

// Baral, Chief of Compliance: Instant and sorcery spells you cast cost {1} less to cast.
// Whenever a spell or ability you control counters a spell, you may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARAL_CHIEF_OF_COMPLIANCE,
        "Baral, Chief of Compliance",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().any_type(&[Instant, Sorcery]),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::counters_spell(Who::You),
            vec![],
            may_draw_then_discard(),
        )
        .with_text("Whenever a spell or ability you control counters a spell, you may draw a card. If you do, discard a card."),
    )
}
