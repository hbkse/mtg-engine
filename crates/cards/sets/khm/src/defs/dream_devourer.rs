use crate::ids::DREAM_DEVOURER;
use mtg_engine_core::ability::{Ability, KeywordAbility, KeywordCost, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Dream Devourer: Each nonland card in your hand without foretell has foretell. Its foretell cost is equal to its mana cost reduced by {2}. (During your turn, you may pay {2} and exile it from your hand face down. Cast it on a later turn for its foretell cost.)
// Whenever you foretell a card, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAM_DEVOURER,
        "Dream Devourer",
        "{1}{B}",
        &["Demon", "Cleric"],
        0,
        3,
    )
    // Rules 702.143d-e / 613.1f: a granted foretell; a card foretold this
    // way keeps that cost in exile.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::card_in_hand()
            .you_own()
            .not_type(CardType::Land)
            .with_keyword_ability(KeywordAbility::Foretell, false),
        ability: Box::new(Ability::Foretell(KeywordCost::ItsManaCostLess(2))),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Foretold).by(Who::You)),
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("Whenever you foretell a card, this creature gets +2/+0 until end of turn."),
    )
}
