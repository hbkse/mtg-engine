use crate::ids::IVY_DANCER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ivy Dancer: {T}: Target creature gains forestwalk until end of turn. (It can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IVY_DANCER,
        "Ivy Dancer",
        "{2}{G}",
        &["Dryad", "Shaman"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Forestwalk),
        )
        .with_text("{T}: Target creature gains forestwalk until end of turn. (It can't be blocked as long as defending player controls a Forest.)"),
    )
}
