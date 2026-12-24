use crate::helpers::*;
use crate::ids::DEMENTIA_BAT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Dementia Bat: Flying
// {4}{B}, Sacrifice this creature: Target player discards two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEMENTIA_BAT,
        "Dementia Bat",
        "{4}{B}",
        &["Phyrexian", "Bat"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{4}{B}"), Cost::SacrificeThis],
            vec![TargetSpec::player()],
            discard_for(2, PlayerRef::Target(0)),
        )
        .with_text("{4}{B}, Sacrifice this creature: Target player discards two cards."),
    )
}
