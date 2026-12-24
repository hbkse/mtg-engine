use crate::helpers::*;
use crate::ids::FLICKERWISP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Flickerwisp: Flying
// When this creature enters, exile another target permanent. Return that card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLICKERWISP, "Flickerwisp", "{1}{W}{W}", &["Elemental"], 3, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::permanent().other())],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // Rule 603.7c: the exiled card, fixed now.
                    at_next_end_step(Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                ]),
            )
            .with_text("When this creature enters, exile another target permanent. Return that card to the battlefield under its owner's control at the beginning of the next end step."),
        )
}
