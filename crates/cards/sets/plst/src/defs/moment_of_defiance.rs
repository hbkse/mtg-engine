use crate::ids::MOMENT_OF_DEFIANCE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Moment of Defiance: Target creature gets +2/+1 and gains lifelink until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOMENT_OF_DEFIANCE, "Moment of Defiance", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 1),
            Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
            Effect::draw(1),
        ]),
    )
}
