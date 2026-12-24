use crate::helpers::*;
use crate::ids::FALTHIS_SHADOWCAT_FAMILIAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Falthis, Shadowcat Familiar: Commanders you control have menace and deathtouch.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    // Rule 903.3: outside a Commander game there is no commander.
    let commanders = || ObjectFilter::permanent().commander().you_control();
    CardDefinition::creature(
        FALTHIS_SHADOWCAT_FAMILIAR,
        "Falthis, Shadowcat Familiar",
        "{2}{B}",
        &["Nightmare", "Cat"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(Ability::grant(commanders(), Keyword::Menace))
    .with_ability(Ability::grant(commanders(), Keyword::Deathtouch))
}
