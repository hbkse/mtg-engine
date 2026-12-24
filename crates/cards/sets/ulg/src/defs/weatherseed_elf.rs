use crate::ids::WEATHERSEED_ELF;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Weatherseed Elf: {T}: Target creature gains forestwalk until end of turn. (It can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WEATHERSEED_ELF, "Weatherseed Elf", "{G}", &["Elf"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::gain_ability(Objects::Target(0), Ability::Keyword(Keyword::Forestwalk)),
            )
            .with_text("{T}: Target creature gains forestwalk until end of turn."),
        )
}
