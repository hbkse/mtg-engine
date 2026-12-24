use crate::helpers::*;
use crate::ids::FLYING_CARPET;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Flying Carpet: {2}, {T}: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FLYING_CARPET, "Flying Carpet", "{4}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("{2}, {T}: Target creature gains flying until end of turn."),
    )
}
