use crate::ids::KINDLED_HEROISM;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Kindled Heroism: Target creature gets +1/+0 and gains first strike until end of turn. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KINDLED_HEROISM, "Kindled Heroism", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::gain_keyword(Objects::Target(0), FirstStrike),
            Effect::scry(1),
        ]),
    )
}
