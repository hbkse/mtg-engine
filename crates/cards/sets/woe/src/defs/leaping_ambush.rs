use crate::ids::LEAPING_AMBUSH;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Leaping Ambush: Target creature gets +1/+3 and gains reach until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LEAPING_AMBUSH, "Leaping Ambush", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 3),
            Effect::gain_keyword(Objects::Target(0), Reach),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
