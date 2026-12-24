use crate::ids::GIVE_IN_TO_VIOLENCE;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Give In to Violence: Target creature gets +2/+2 and gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GIVE_IN_TO_VIOLENCE, "Give In to Violence", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::gain_keyword(Objects::Target(0), Lifelink),
        ]),
    )
}
