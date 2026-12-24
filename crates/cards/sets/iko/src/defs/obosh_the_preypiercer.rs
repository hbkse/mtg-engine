use crate::ids::OBOSH_THE_PREYPIERCER;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mechanics::companion::CompanionCondition;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Obosh, the Preypiercer: Companion — Your starting deck contains only cards with odd mana values and land cards. (If this card is your chosen companion, you may put it into your hand from outside the game for {3} as a sorcery.)
// If a source you control with an odd mana value would deal damage to a permanent or player, it deals double that damage to that permanent or player instead.
pub fn card() -> CardDefinition {
    let odd = || ObjectFilter::in_zone(FilterZone::Any).with(Predicate::ManaValueParity(1));
    CardDefinition::creature(
        OBOSH_THE_PREYPIERCER,
        "Obosh, the Preypiercer",
        "{3}{B/R}{B/R}",
        &["Hellion", "Horror"],
        3,
        5,
    )
    .legendary()
    .with_ability(Ability::companion(CompanionCondition::EachCard {
        cards: ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
        must: odd(),
    }))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            to: None,
            source: odd().you_control(),
            opponents_only: false,
            to_player: None,
            combat: None,
        },
        instead: Instead::Double,
    }))
}
