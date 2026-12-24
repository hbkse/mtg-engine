use crate::ids::DEMONIC_GIFTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Demonic Gifts: Until end of turn, target creature gets +2/+0 and gains "When this creature dies, return it to the battlefield under its owner's control."
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEMONIC_GIFTS, "Demonic Gifts", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 0),
            Effect::gain_ability(
                Objects::Target(0),
                Ability::when_dies(Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                })
                .with_text(
                    "When this creature dies, return it to the battlefield under its owner's control.",
                ),
            ),
        ]),
    )
}
