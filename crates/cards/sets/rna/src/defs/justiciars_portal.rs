use crate::ids::JUSTICIARS_PORTAL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Justiciar's Portal: Exile target creature you control, then return that card to the battlefield under its owner's control. It gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JUSTICIARS_PORTAL, "Justiciar's Portal", "{1}{W}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            }
            .named("entered"),
            Effect::gain_keyword(Objects::named("entered"), Keyword::FirstStrike),
        ]),
    )
}
