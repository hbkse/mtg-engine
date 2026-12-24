use crate::helpers::*;
use crate::ids::SOLPHIM_MAYHEM_DOMINUS;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Solphim, Mayhem Dominus: If a source you control would deal noncombat damage to an opponent or a permanent an opponent controls, it deals double that damage to that player or permanent instead.
// {1}{R/P}{R/P}, Discard two cards: Put an indestructible counter on Solphim. ({R/P} can be paid with either {R} or 2 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLPHIM_MAYHEM_DOMINUS,
        "Solphim, Mayhem Dominus",
        "{2}{R}{R}",
        &["Phyrexian", "Horror"],
        5,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
            opponents_only: true,
            combat: Some(false),
            to: None,
            to_player: None,
        },
        instead: Instead::Double,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R/P}{R/P}"), Cost::DiscardCard, Cost::DiscardCard],
            vec![],
            put_counters(
                mtg_engine_core::effect::Objects::This,
                mtg_engine_core::object::CounterKind::Named("indestructible".into()),
                1,
            ),
        )
        .with_text("{1}{R/P}{R/P}, Discard two cards: Put an indestructible counter on Solphim."),
    )
}
