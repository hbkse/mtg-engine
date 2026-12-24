use crate::helpers::*;
use crate::ids::MOONLIT_LAMENTER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Moonlit Lamenter: This creature enters with a -1/-1 counter on it.
// {1}{W}, Remove a counter from this creature: Draw a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOONLIT_LAMENTER,
        "Moonlit Lamenter",
        "{2}{W}",
        &["Treefolk", "Cleric"],
        2,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{1}{W}"),
                Cost::remove_counters_from(ObjectFilter::attached_self(), None, 1),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "{1}{W}, Remove a counter from this creature: Draw a card. Activate only as a sorcery.",
        ),
    )
}
