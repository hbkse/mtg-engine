use crate::helpers::*;
use crate::ids::PSEUDODRAGON_FAMILIAR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Pseudodragon Familiar: Flying
// {2}{U}: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PSEUDODRAGON_FAMILIAR,
        "Pseudodragon Familiar",
        "{2}{U}",
        &["Dragon"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("{2}{U}: Target creature gains flying until end of turn."),
    )
}
