use crate::helpers::*;
use crate::ids::RHODA_GEIST_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rhoda, Geist Avenger: Partner with Timin, Youthful Geist (When this creature enters, target player may put Timin into their hand from their library, then shuffle.)
// Vigilance
// Whenever a creature an opponent controls becomes tapped, if it isn't being declared as an attacker, put a +1/+1 counter on Rhoda.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHODA_GEIST_AVENGER,
        "Rhoda, Geist Avenger",
        "{3}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
    // Rule 702.124j.
    .partner_with("Timin, Youthful Geist")
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            // Rule 508.1f: not as it's declared an attacker.
            Trigger::On(
                EventFilter::new(EventKind::Tapped)
                    .object(ObjectFilter::creature().opponent_controls())
                    .without(EventPredicate::TappedAttacking),
            ),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever a creature an opponent controls becomes tapped, if it isn't being declared as an attacker, put a +1/+1 counter on Rhoda."),
    )
}
