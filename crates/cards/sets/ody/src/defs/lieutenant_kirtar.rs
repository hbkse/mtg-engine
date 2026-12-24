use crate::helpers::*;
use crate::ids::LIEUTENANT_KIRTAR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lieutenant Kirtar: Flying
// {1}{W}, Sacrifice Lieutenant Kirtar: Exile target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIEUTENANT_KIRTAR,
        "Lieutenant Kirtar",
        "{1}{W}{W}",
        &["Bird", "Soldier"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("{1}{W}, Sacrifice Lieutenant Kirtar: Exile target attacking creature."),
    )
}
