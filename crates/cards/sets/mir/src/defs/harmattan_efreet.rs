use crate::helpers::*;
use crate::ids::HARMATTAN_EFREET;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Harmattan Efreet: Flying
// {1}{U}{U}: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARMATTAN_EFREET,
        "Harmattan Efreet",
        "{2}{U}{U}",
        &["Efreet"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}{U}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Flying),
        )
        .with_text("{1}{U}{U}: Target creature gains flying until end of turn."),
    )
}
