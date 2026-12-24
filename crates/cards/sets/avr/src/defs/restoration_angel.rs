use crate::helpers::*;
use crate::ids::RESTORATION_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Restoration Angel: Flash
// Flying
// When this creature enters, you may exile target non-Angel creature you control, then return that card to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RESTORATION_ANGEL, "Restoration Angel", "{3}{W}", &["Angel"], 3, 4)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control().not_subtype("Angel"))],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::exile(Objects::Target(0)).named("exiled"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: false,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        },
                    ])),
                },
            )
            .with_text("When this creature enters, you may exile target non-Angel creature you control, then return that card to the battlefield under your control."),
        )
}
