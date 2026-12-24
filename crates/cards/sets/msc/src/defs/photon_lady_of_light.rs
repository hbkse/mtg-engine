use crate::ids::PHOTON_LADY_OF_LIGHT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Photon, Lady of Light: Flying
// Whenever Photon attacks, exile up to one other target creature you control, then return that card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHOTON_LADY_OF_LIGHT,
        "Photon, Lady of Light",
        "{3}{W}",
        &["Human", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature().you_control().other().optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // "That card": the object it became in exile (400.7j).
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("Whenever Photon attacks, exile up to one other target creature you control, then return that card to the battlefield under its owner's control."),
    )
}
