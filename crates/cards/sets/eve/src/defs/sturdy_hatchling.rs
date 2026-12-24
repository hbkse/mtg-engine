use crate::helpers::*;
use crate::ids::STURDY_HATCHLING;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Sturdy Hatchling: This creature enters with four -1/-1 counters on it.
// {G/U}: This creature gains shroud until end of turn. (It can't be the target of spells or abilities.)
// Whenever you cast a green spell, remove a -1/-1 counter from this creature.
// Whenever you cast a blue spell, remove a -1/-1 counter from this creature.
pub fn card() -> CardDefinition {
    let remove_counter = |color: Color| {
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(color)),
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
    };
    CardDefinition::creature(
        STURDY_HATCHLING,
        "Sturdy Hatchling",
        "{3}{G/U}",
        &["Elemental"],
        6,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(4),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{G/U}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Shroud),
        )
        .with_text("{G/U}: This creature gains shroud until end of turn."),
    )
    .with_ability(
        remove_counter(Color::Green).with_text(
            "Whenever you cast a green spell, remove a -1/-1 counter from this creature.",
        ),
    )
    .with_ability(
        remove_counter(Color::Blue).with_text(
            "Whenever you cast a blue spell, remove a -1/-1 counter from this creature.",
        ),
    )
}
