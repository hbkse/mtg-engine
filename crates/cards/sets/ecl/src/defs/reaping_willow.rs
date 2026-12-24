use crate::helpers::*;
use crate::ids::REAPING_WILLOW;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reaping Willow: Lifelink
// This creature enters with two -1/-1 counters on it.
// {1}{W/B}, Remove two counters from this creature: Return target creature card with mana value 3 or less from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REAPING_WILLOW,
        "Reaping Willow",
        "{1}{W/B}{W/B}{W/B}",
        &["Treefolk", "Cleric"],
        3,
        6,
    )
    .with_keywords(&[Lifelink])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{1}{W/B}"),
                Cost::remove_counters_from(ObjectFilter::attached_self(), None, 2),
            ],
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(3),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("{1}{W/B}, Remove two counters from this creature: Return target creature card with mana value 3 or less from your graveyard to the battlefield. Activate only as a sorcery."),
    )
}
