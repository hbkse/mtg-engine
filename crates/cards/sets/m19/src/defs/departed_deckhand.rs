use crate::helpers::*;
use crate::ids::DEPARTED_DECKHAND;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Departed Deckhand: When this creature becomes the target of a spell, sacrifice it.
// This creature can't be blocked except by Spirits.
// {3}{U}: Another target creature you control can't be blocked this turn except by Spirits.
pub fn card() -> CardDefinition {
    let non_spirits = || ObjectFilter::creature().not_subtype("Spirit");
    CardDefinition::creature(
        DEPARTED_DECKHAND,
        "Departed Deckhand",
        "{1}{U}",
        &["Spirit", "Pirate"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::attached_self())
                    .by(Who::Any)
                    .with(EventPredicate::TargetedByAbility(false)),
            ),
            vec![],
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text("When this creature becomes the target of a spell, sacrifice it."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(non_spirits()),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{3}{U}"))],
            vec![TargetSpec::object(
                ObjectFilter::creature().you_control().other(),
            )],
            Effect::restrict(
                Objects::Target(0),
                Restriction::CantBeBlockedBy(non_spirits()),
            ),
        )
        .with_text("{3}{U}: Another target creature you control can't be blocked this turn except by Spirits."),
    )
}
