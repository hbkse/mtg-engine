use crate::ids::NECROBITE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Necrobite: Target creature gains deathtouch until end of turn. Regenerate it. (The next time that creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(NECROBITE, "Necrobite", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
            Effect::regenerate(Objects::Target(0)),
        ]),
    )
}
