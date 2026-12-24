use crate::ids::TAINTED_STRIKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tainted Strike: Target creature gets +1/+0 and gains infect until end of turn. (It deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TAINTED_STRIKE, "Tainted Strike", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::gain_keyword(Objects::Target(0), Keyword::Infect),
        ]),
    )
}
