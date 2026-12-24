use crate::helpers::*;
use crate::ids::UNFORTUNATE_ACCIDENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Unfortunate Accident: Spree (Choose one or more additional costs.)
// + {2}{B} — Destroy target creature.
// + {1} — Create a 1/1 red Mercenary creature token with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNFORTUNATE_ACCIDENT, "Unfortunate Accident", "{B}").spree(vec![
        (
            "{2}{B}",
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        ),
        ("{1}", vec![], create_mercenary(Amount::Fixed(1))),
    ])
}
