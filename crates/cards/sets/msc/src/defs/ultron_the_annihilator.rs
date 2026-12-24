use crate::helpers::*;
use crate::ids::ULTRON_THE_ANNIHILATOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ultron the Annihilator: Flying
// Whenever Ultron enters or attacks, create a 2/2 colorless Robot Villain artifact creature token.
// Whenever another artifact is put into your graveyard from the battlefield or an artifact card is put into your graveyard from anywhere other than the battlefield, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULTRON_THE_ANNIHILATOR,
        "Ultron the Annihilator",
        "{3}{B}{B}",
        &["Robot", "Villain"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::create_tokens(token("msc", token_ids::ROBOT_VILLAIN), 1),
        )
        .with_text("Whenever Ultron enters or attacks, create a 2/2 colorless Robot Villain artifact creature token."),
    )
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
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever another artifact is put into your graveyard from the battlefield or an artifact card is put into your graveyard from anywhere other than the battlefield, each opponent loses 1 life."),
    )
}
