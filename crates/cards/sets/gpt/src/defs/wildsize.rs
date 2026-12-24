use crate::ids::WILDSIZE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Wildsize: Target creature gets +2/+2 and gains trample until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WILDSIZE, "Wildsize", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            Effect::draw(1),
        ]),
    )
}
