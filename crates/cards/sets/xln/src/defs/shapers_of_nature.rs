use crate::helpers::*;
use crate::ids::SHAPERS_OF_NATURE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Shapers of Nature: {3}{G}: Put a +1/+1 counter on target creature.
// {2}{U}, Remove a +1/+1 counter from a creature you control: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAPERS_OF_NATURE,
        "Shapers of Nature",
        "{1}{G}{U}",
        &["Merfolk", "Shaman"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text("{3}{G}: Put a +1/+1 counter on target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{U}"),
                Cost::remove_counters_from(
                    ObjectFilter::creature().you_control(),
                    CounterKind::PlusOnePlusOne,
                    1,
                ),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}{U}, Remove a +1/+1 counter from a creature you control: Draw a card."),
    )
}
