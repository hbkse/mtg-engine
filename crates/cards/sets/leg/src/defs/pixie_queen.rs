use crate::helpers::*;
use crate::ids::PIXIE_QUEEN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Pixie Queen: Flying
// {G}{G}{G}, {T}: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PIXIE_QUEEN, "Pixie Queen", "{2}{G}{G}", &["Faerie"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{G}{G}{G}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            )
            .with_text("{G}{G}{G}, {T}: Target creature gains flying until end of turn."),
        )
}
