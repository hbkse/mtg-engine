use crate::helpers::*;
use crate::ids::TAKENO_SAMURAI_GENERAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Takeno, Samurai General: Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
// Each other Samurai creature you control gets +1/+1 for each point of bushido it has.
pub fn card() -> CardDefinition {
    // Rule 613.4c: computed for each Samurai.
    let points = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::TotalBushido,
    };
    CardDefinition::creature(
        TAKENO_SAMURAI_GENERAL,
        "Takeno, Samurai General",
        "{5}{W}",
        &["Human", "Samurai"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::bushido(2))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control().subtype("Samurai").other(),
        power: points(),
        toughness: points(),
    }))
}
