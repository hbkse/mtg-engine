use crate::ids::RAKING_CLAWS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Raking Claws: Target creature gains double strike until end of turn.
// Cycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAKING_CLAWS, "Raking Claws", "{1}{R}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
        )
}
