use crate::helpers::*;
use crate::ids::WAR_CHARIOT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// War Chariot: {3}, {T}: Target creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WAR_CHARIOT, "War Chariot", "{3}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        )
        .with_text("{3}, {T}: Target creature gains trample until end of turn."),
    )
}
