use crate::ids::FERVENT_STRIKE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fervent Strike: Target creature gets +1/+0 and gains first strike and haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FERVENT_STRIKE, "Fervent Strike", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        ]),
    )
}
