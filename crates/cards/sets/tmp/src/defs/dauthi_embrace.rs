use crate::helpers::*;
use crate::ids::DAUTHI_EMBRACE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Dauthi Embrace: {B}{B}: Target creature gains shadow until end of turn. (It can block or be blocked by only creatures with shadow.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DAUTHI_EMBRACE, "Dauthi Embrace", "{2}{B}").with_ability(
        Ability::activated(
            vec![mana("{B}{B}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Shadow),
        )
        .with_text("{B}{B}: Target creature gains shadow until end of turn."),
    )
}
