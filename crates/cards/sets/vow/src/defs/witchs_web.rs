use crate::ids::WITCHS_WEB;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Witch's Web: Target creature gets +3/+3 and gains reach until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WITCHS_WEB, "Witch's Web", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 3),
            Effect::gain_keyword(Objects::Target(0), Keyword::Reach),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
