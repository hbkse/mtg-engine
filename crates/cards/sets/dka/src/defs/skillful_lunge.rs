use crate::ids::SKILLFUL_LUNGE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skillful Lunge: Target creature gets +2/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SKILLFUL_LUNGE, "Skillful Lunge", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::seq(vec![
            Effect::pump(0, 2, 0),
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        ]),
    )
}
