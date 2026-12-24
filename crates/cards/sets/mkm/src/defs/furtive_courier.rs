use crate::helpers::loot;
use crate::ids::FURTIVE_COURIER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Furtive Courier: This creature can't be blocked as long as you've sacrificed an artifact this turn.
// Whenever this creature attacks, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURTIVE_COURIER,
        "Furtive Courier",
        "{2}{U}",
        &["Merfolk", "Advisor"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Conditional {
        condition: Condition::Happened {
            event: EventFilter::new(EventKind::Sacrificed)
                .by(Who::You)
                .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact)),
            window: Window::ThisTurn,
        },
        ability: Box::new(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        }),
    }))
    .with_ability(
        Ability::when_attacks(loot())
            .with_text("Whenever this creature attacks, draw a card, then discard a card."),
    )
}
