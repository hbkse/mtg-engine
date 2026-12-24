use crate::ids::WISPWEAVER_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wispweaver Angel: Flying
// When this creature enters, you may exile another target creature you control, then return that card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WISPWEAVER_ANGEL,
        "Wispweaver Angel",
        "{4}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().you_control().other())],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // Rule 400.7: the returned card is a new object.
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ])),
            },
        )
        .with_text("When this creature enters, you may exile another target creature you control, then return that card to the battlefield under its owner's control."),
    )
}
