use crate::helpers::*;
use crate::ids::ELEGANT_ENTOURAGE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Elegant Entourage: Alliance — Whenever another creature you control enters, target creature other than this creature gets +1/+1 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELEGANT_ENTOURAGE,
        "Elegant Entourage",
        "{3}{G}",
        &["Elf", "Druid"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![TargetSpec::creature().other()],
            Effect::seq(vec![
                Effect::pump(0, 1, 1),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            ]),
        )
        .with_text("Alliance — Whenever another creature you control enters, target creature other than this creature gets +1/+1 and gains trample until end of turn."),
    )
}
