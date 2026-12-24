use crate::helpers::*;
use crate::ids::KETRAMOSE_THE_NEW_DAWN;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ketramose, the New Dawn: Menace, lifelink, indestructible
// Ketramose can't attack or block unless there are seven or more cards in exile.
// Whenever one or more cards are put into exile from graveyards and/or the battlefield during your turn, you draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    // Cards (not tokens) put into exile from the given zone.
    let exiled_from = |zone: FilterZone| {
        Trigger::OneOrMore(
            EventFilter::new(EventKind::ZoneChange)
                .from(zone)
                .to(FilterZone::Exile)
                .object(ObjectFilter::in_zone(FilterZone::Any).token(false)),
        )
    };
    CardDefinition::creature(
        KETRAMOSE_THE_NEW_DAWN,
        "Ketramose, the New Dawn",
        "{1}{W}{B}",
        &["God"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace, Keyword::Lifelink, Keyword::Indestructible])
    .with_ability(self_static(
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_exile()),
            n: 7,
        })),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::AnyOf(vec![
                    exiled_from(FilterZone::Graveyard),
                    exiled_from(FilterZone::Battlefield),
                ])),
                condition: Condition::YourTurn,
            },
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Whenever one or more cards are put into exile from graveyards and/or the battlefield during your turn, you draw a card and lose 1 life."),
    )
}
