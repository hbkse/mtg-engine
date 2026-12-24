use crate::helpers::*;
use crate::ids::ULTRONS_AUXILIARY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ultron's Auxiliary: Menace
// Whenever another artifact is put into your graveyard from the battlefield or an artifact card is put into your graveyard from anywhere other than the battlefield, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULTRONS_AUXILIARY,
        "Ultron's Auxiliary",
        "{1}{B}",
        &["Robot", "Villain"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::put_into_graveyard_from(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_own()
                        .other(),
                    FilterZone::Battlefield,
                ),
                Trigger::On(
                    EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Graveyard)
                        .without(EventPredicate::From(FilterZone::Battlefield))
                        // Rule 108.2: a card, so not a countered copy of a spell.
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Artifact)
                                .you_own()
                                .represented_by_card(),
                        ),
                ),
            ]),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever another artifact is put into your graveyard from the battlefield or an artifact card is put into your graveyard from anywhere other than the battlefield, put a +1/+1 counter on this creature."),
    )
}
