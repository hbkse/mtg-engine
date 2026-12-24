use crate::ids::RETURN_TO_ACTION;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Return to Action: Until end of turn, target creature gets +1/+0 and gains lifelink and "When this creature dies, return it to the battlefield tapped under its owner's control."
pub fn card() -> CardDefinition {
    CardDefinition::instant(RETURN_TO_ACTION, "Return to Action", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 0),
            Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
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
