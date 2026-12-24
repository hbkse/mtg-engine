use crate::helpers::*;
use crate::ids::TEMUR_BATTLE_RAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Temur Battle Rage: Target creature gains double strike until end of turn.
// Ferocious — That creature also gains trample until end of turn if you control a creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEMUR_BATTLE_RAGE, "Temur Battle Rage", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
            Effect::when(
                ferocious(),
                Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            ),
        ]),
    )
}
