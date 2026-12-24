use crate::ids::OVERFLOW_SUBMATRIX;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Overflow Submatrix: Once during each of your turns, you may cast an artifact creature spell from your graveyard. If you cast a spell this way, that artifact creature enters with a finality counter on it. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVERFLOW_SUBMATRIX,
        "Overflow Submatrix",
        "{2}{B}",
        &["Borg"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    // Rule 601.3: once during each of your turns.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_own()
            .with_type(CardType::Creature)
            .with(Predicate::Type(vec![CardType::Artifact])),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    // Rule 122.1h: the finality counter, put on as it enters.
    .with_ability(Ability::Static(StaticAbility::GrantToPlayedThisWay(
        Box::new(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::finality(),
            count: 1.into(),
            condition: None,
        })),
    )))
}
