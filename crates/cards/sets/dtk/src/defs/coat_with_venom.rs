use crate::ids::COAT_WITH_VENOM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Coat with Venom: Target creature gets +1/+2 and gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(COAT_WITH_VENOM, "Coat with Venom", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 2),
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
        ]),
    )
}
