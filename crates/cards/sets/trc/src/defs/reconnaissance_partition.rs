use crate::helpers::*;
use crate::ids::RECONNAISSANCE_PARTITION;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Reconnaissance Partition: This creature enters with two charge counters on it.
// {T}, Remove a counter from this creature: Choose one —
// • Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// • Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECONNAISSANCE_PARTITION,
        "Reconnaissance Partition",
        "{4}",
        &["Borg"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("charge"),
        count: Amount::Fixed(2),
        condition: None,
    }))
    // Rule 700.2a: the mode is chosen as it's activated.
    .with_ability(
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(
                    vec![],
                    search_basic_lands(1, CardDestination::BattlefieldTapped),
                ),
                SpellMode::new(vec![], Effect::draw(1)),
            ],
            ..ActivatedAbility::new(
                vec![
                    Cost::Tap,
                    // A counter of any kind.
                    Cost::remove_counters_from(ObjectFilter::attached_self(), None, 1),
                ],
                vec![],
                Effect::seq(vec![]),
            )
        })
        .with_text("{T}, Remove a counter from this creature: Choose one —"),
    )
}
