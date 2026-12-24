use crate::helpers::delirium;
use crate::ids::VIOLENT_URGE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Violent Urge: Target creature gets +1/+0 and gains first strike until end of turn.
// Delirium — If there are four or more card types among cards in your graveyard, that creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VIOLENT_URGE, "Violent Urge", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::gain_keyword(Objects::Target(0), FirstStrike),
            Effect::when(
                delirium(),
                Effect::gain_keyword(Objects::Target(0), DoubleStrike),
            ),
        ]),
    )
}
