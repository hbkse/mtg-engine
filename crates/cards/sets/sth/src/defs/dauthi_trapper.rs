use crate::ids::DAUTHI_TRAPPER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dauthi Trapper: {T}: Target creature gains shadow until end of turn. (It can block or be blocked by only creatures with shadow.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUTHI_TRAPPER,
        "Dauthi Trapper",
        "{2}{B}",
        &["Dauthi", "Minion"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Shadow),
        )
        .with_text("{T}: Target creature gains shadow until end of turn."),
    )
}
