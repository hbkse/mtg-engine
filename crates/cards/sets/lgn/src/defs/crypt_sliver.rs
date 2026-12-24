use crate::helpers::*;
use crate::ids::CRYPT_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crypt Sliver: All Slivers have "{T}: Regenerate target Sliver."
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRYPT_SLIVER, "Crypt Sliver", "{1}{B}", &["Sliver"], 1, 1)
        .with_ability(have(
            of_type("Sliver"),
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(of_type("Sliver"))],
                Effect::regenerate(Objects::Target(0)),
            )
            .with_text("{T}: Regenerate target Sliver."),
        ))
}
