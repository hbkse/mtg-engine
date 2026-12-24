use crate::helpers::*;
use crate::ids::CROWDS_FAVOR;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Crowd's Favor: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Target creature gets +1/+0 and gains first strike until end of turn. (It deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CROWDS_FAVOR, "Crowd's Favor", "{R}")
        .with_keywords(&[Convoke])
        .spell(
            vec![TargetSpec::creature()],
            pump_and_grant(0, 1, 0, FirstStrike),
        )
}
