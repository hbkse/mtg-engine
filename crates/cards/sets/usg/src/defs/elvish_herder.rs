use crate::helpers::*;
use crate::ids::ELVISH_HERDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Elvish Herder: {G}: Target creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELVISH_HERDER, "Elvish Herder", "{G}", &["Elf"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        )
        .with_text("{G}: Target creature gains trample until end of turn."),
    )
}
