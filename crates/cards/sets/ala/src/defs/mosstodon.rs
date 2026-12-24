use crate::helpers::*;
use crate::ids::MOSSTODON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mosstodon: {1}: Target creature with power 5 or greater gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOSSTODON,
        "Mosstodon",
        "{4}{G}",
        &["Plant", "Elephant"],
        5,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(ObjectFilter::creature().min_power(5))],
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        )
        .with_text("{1}: Target creature with power 5 or greater gains trample until end of turn."),
    )
}
