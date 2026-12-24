use crate::helpers::*;
use crate::ids::BLIZZARD_STRIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blizzard Strix: Flash
// Flying
// When this creature enters, if you control another snow permanent, exile target permanent other than this creature. Return that card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLIZZARD_STRIX, "Blizzard Strix", "{4}{U}", &["Bird"], 3, 2)
        .with_supertype(Supertype::Snow)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(
            // Rule 603.4: an intervening "if".
            Ability::triggered_if(
                Trigger::this_enters(),
                control_at_least(
                    ObjectFilter::permanent().supertype(Supertype::Snow).you_control().other(),
                    1,
                ),
                vec![TargetSpec::object(ObjectFilter::permanent().other())],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // Rules 603.7c / 400.7j: the exiled card, fixed now; a
                    // token ceases to exist and doesn't return.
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
            .with_text("When this creature enters, if you control another snow permanent, exile target permanent other than this creature. Return that card to the battlefield under its owner's control at the beginning of the next end step."),
        )
}
