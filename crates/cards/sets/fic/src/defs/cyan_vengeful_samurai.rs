use crate::helpers::*;
use crate::ids::CYAN_VENGEFUL_SAMURAI;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cyan, Vengeful Samurai: This spell costs {1} less to cast for each creature card in your graveyard.
// Double strike
// Whenever one or more creature cards leave your graveyard, put a +1/+1 counter on Cyan.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CYAN_VENGEFUL_SAMURAI,
        "Cyan, Vengeful Samurai",
        "{6}{W}",
        &["Human", "Samurai"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(creature_card_in_your_graveyard()),
        condition: None,
    })
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Graveyard)
                    .object(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .you_own()
                            .with_type(CardType::Creature)
                            .token(false),
                    ),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever one or more creature cards leave your graveyard, put a +1/+1 counter on Cyan."),
    )
}
