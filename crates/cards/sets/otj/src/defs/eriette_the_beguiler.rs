use crate::ids::ERIETTE_THE_BEGUILER;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Eriette, the Beguiler: Lifelink
// Whenever an Aura you control becomes attached to a nonland permanent an opponent controls with mana value less than or equal to that Aura's mana value, gain control of that permanent for as long as that Aura is attached to it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERIETTE_THE_BEGUILER,
        "Eriette, the Beguiler",
        "{1}{W}{U}{B}",
        &["Human", "Warlock"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Lifelink])
    .with_ability(
        // Rules 603.2 / 202.3: the mana values are compared as the Aura
        // becomes attached (part of the trigger event, not an intervening
        // "if").
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::BecameAttached)
                    .object(
                        ObjectFilter::permanent()
                            .except(ObjectFilter::permanent().with_type(CardType::Land))
                            .opponent_controls(),
                    )
                    .source(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .subtype("Aura")
                            .you_control(),
                    )
                    .with(EventPredicate::ManaValueAtMostSources),
            ),
            vec![],
            // Rule 611.2b: over once that Aura (the same object, 400.7)
            // is no longer attached to that permanent.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::Matches {
                    what: Objects::TriggeringOther,
                    filter: ObjectFilter::permanent().with(Predicate::AttachedTo(Box::new(
                        ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
                    ))),
                },
                effect: Box::new(Effect::GainControl {
                    what: Objects::Triggering,
                    player: PlayerRef::Controller,
                    // `ForAsLongAs` replaces the "until end of turn"
                    // duration with its own.
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("Whenever an Aura you control becomes attached to a nonland permanent an opponent controls with mana value less than or equal to that Aura's mana value, gain control of that permanent for as long as that Aura is attached to it."),
    )
}
