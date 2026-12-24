use crate::helpers::*;
use crate::ids::URZA_CHIEF_ARTIFICER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::Predicate;

// Urza, Chief Artificer: Affinity for artifact creatures (This spell costs {1} less to cast for each artifact creature you control.)
// Artifact creatures you control have menace.
// At the beginning of your end step, create a 0/0 colorless Construct artifact creature token with "This token gets +1/+1 for each artifact you control."
pub fn card() -> CardDefinition {
    let artifact_creatures =
        || creatures_you_control().with(Predicate::Type(vec![CardType::Artifact]));
    CardDefinition::creature(URZA_CHIEF_ARTIFICER, "Urza, Chief Artificer", "{3}{W}{U}{B}", &["Human", "Artificer"], 4, 5)
.legendary()
.with_ability(Ability::Affinity(artifact_creatures()))
.with_ability(Ability::grant(artifact_creatures(), Keyword::Menace))
.with_ability(Ability::triggered(
    Trigger::your_end_step(),
    vec![],
    Effect::create_tokens(token("brc", token_ids::CONSTRUCT_0_0_COLORLESS), 1),
).with_text("At the beginning of your end step, create a 0/0 colorless Construct artifact creature token with \"This token gets +1/+1 for each artifact you control.\""))
}
