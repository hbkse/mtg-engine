use crate::helpers::*;
use crate::ids::GUIDED_STRIKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Guided Strike: Target creature gets +1/+0 and gains first strike until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GUIDED_STRIKE, "Guided Strike", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            pump_and_grant(0, 1, 0, Keyword::FirstStrike),
            Effect::draw(1),
        ]),
    )
}
