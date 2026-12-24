use crate::ids::NOCTIS_PRINCE_OF_LUCIS;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Noctis, Prince of Lucis: Lifelink
// You may cast artifact spells from your graveyard by paying 3 life in addition to paying their other costs. If you cast a spell this way, that artifact enters with a finality counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOCTIS_PRINCE_OF_LUCIS,
        "Noctis, Prince of Lucis",
        "{1}{W}{U}{B}",
        &["Human", "Noble"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Lifelink])
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_control()
            .with_type(CardType::Artifact),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        // Rule 118.8: life paid in addition to the other costs.
        additional_costs: vec![Cost::PayLife(3)],
        life_for_mana_value: false,
    }))
    // Rule 122.1h: the finality counter, put on as the artifact enters.
    .with_ability(Ability::Static(StaticAbility::GrantToPlayedThisWay(
        Box::new(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::finality(),
            count: 1.into(),
            condition: None,
        })),
    )))
}
