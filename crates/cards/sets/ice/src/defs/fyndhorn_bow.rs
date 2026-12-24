use crate::helpers::*;
use crate::ids::FYNDHORN_BOW;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fyndhorn Bow: {3}, {T}: Target creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FYNDHORN_BOW, "Fyndhorn Bow", "{2}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        )
        .with_text("{3}, {T}: Target creature gains first strike until end of turn."),
    )
}
