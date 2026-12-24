use crate::helpers::*;
use crate::ids::IRON_LANCE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Iron Lance: {3}, {T}: Target creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IRON_LANCE, "Iron Lance", "{2}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        )
        .with_text("{3}, {T}: Target creature gains first strike until end of turn."),
    )
}
