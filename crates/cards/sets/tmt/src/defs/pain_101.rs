use crate::ids::PAIN_101;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Pain 101: Until end of turn, target creature gains deathtouch and "When this creature dies, return it to the battlefield tapped under its owner's control."
pub fn card() -> CardDefinition {
    CardDefinition::instant(PAIN_101, "Pain 101", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
            Effect::gain_ability(
                Objects::Target(0),
                Ability::when_dies(Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                })
                .with_text("When this creature dies, return it to the battlefield tapped under its owner's control."),
            ),
        ]),
    )
}
