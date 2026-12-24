use crate::ids::MAGIC_DAMPER;
use mtg_engine_core::ability::Keyword::Hexproof;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Magic Damper: Target creature you control gets +1/+1 and gains hexproof until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAGIC_DAMPER, "Magic Damper", "{U}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::pump(0, 1, 1),
            Effect::gain_keyword(Objects::Target(0), Hexproof),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
