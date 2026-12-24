use crate::helpers::*;
use crate::ids::THE_BALROG_DURINS_BANE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Balrog, Durin's Bane: This spell costs {1} less to cast for each permanent sacrificed this turn.
// Haste
// The Balrog can't be blocked except by legendary creatures.
// When The Balrog dies, destroy target artifact or creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_BALROG_DURINS_BANE,
        "The Balrog, Durin's Bane",
        "{5}{B}{R}",
        &["Avatar", "Demon"],
        7,
        5,
    )
    .legendary()
    // Rule 118.7a; any player's sacrifices.
    .with_ability(Ability::CostsLessBy(Amount::CountEvents {
        event: EventFilter::new(EventKind::Sacrificed),
        window: Window::ThisTurn,
    }))
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature().not_supertype(Supertype::Legendary),
        ),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                artifact_or_creature().opponent_controls(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "When The Balrog dies, destroy target artifact or creature an opponent controls.",
        ),
    )
}
