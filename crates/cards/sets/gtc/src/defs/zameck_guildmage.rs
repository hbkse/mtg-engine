use crate::helpers::*;
use crate::ids::ZAMECK_GUILDMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Zameck Guildmage: {G}{U}: This turn, each creature you control enters with an additional +1/+1 counter on it.
// {G}{U}, Remove a +1/+1 counter from a creature you control: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZAMECK_GUILDMAGE,
        "Zameck Guildmage",
        "{G}{U}",
        &["Elf", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}{U}")],
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::EntersWithCounters {
                filter: creatures_you_control(),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
                condition: None,
            })]),
        )
        .with_text("{G}{U}: This turn, each creature you control enters with an additional +1/+1 counter on it."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{G}{U}"),
                Cost::remove_counters_from(creatures_you_control(), CounterKind::PlusOnePlusOne, 1),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{G}{U}, Remove a +1/+1 counter from a creature you control: Draw a card."),
    )
}
