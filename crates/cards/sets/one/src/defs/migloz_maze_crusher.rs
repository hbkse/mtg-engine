use crate::helpers::*;
use crate::ids::MIGLOZ_MAZE_CRUSHER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Migloz, Maze Crusher: Migloz enters with five oil counters on it.
// {1}, Remove an oil counter from Migloz: It gains vigilance and menace until end of turn.
// {2}, Remove two oil counters from Migloz: It gets +2/+2 until end of turn.
// {3}, Remove three oil counters from Migloz: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    let remove = |count: u32| Cost::RemoveCounters {
        counter: oil(),
        count,
    };
    CardDefinition::creature(
        MIGLOZ_MAZE_CRUSHER,
        "Migloz, Maze Crusher",
        "{1}{R}{G}",
        &["Phyrexian", "Beast"],
        4,
        4,
    )
    .legendary()
    .with_ability(enters_with_oil(5))
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), remove(1)],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Vigilance),
                Effect::gain_keyword(Objects::This, Keyword::Menace),
            ]),
        )
        .with_text("{1}, Remove an oil counter from Migloz: It gains vigilance and menace until end of turn."),
    )
    .with_ability(
        Ability::activated(vec![mana("{2}"), remove(2)], vec![], Effect::pump_self(2, 2))
            .with_text("{2}, Remove two oil counters from Migloz: It gets +2/+2 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), remove(3)],
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{3}, Remove three oil counters from Migloz: Destroy target artifact or enchantment."),
    )
}
