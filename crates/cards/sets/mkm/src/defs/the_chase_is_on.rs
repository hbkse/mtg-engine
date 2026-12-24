use crate::ids::THE_CHASE_IS_ON;
use mtg_engine_core::ability::Keyword::FirstStrike;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// The Chase Is On: Target creature gets +3/+0 and gains first strike until end of turn. Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(THE_CHASE_IS_ON, "The Chase Is On", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 0),
            Effect::gain_keyword(Objects::Target(0), FirstStrike),
            Effect::investigate(),
        ]),
    )
}
