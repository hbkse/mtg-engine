use crate::helpers::*;
use crate::ids::SILVER_SURFER_COSMIC_VOYAGER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Silver Surfer, Cosmic Voyager: Flash
// Flying
// When Silver Surfer enters, exile any number of other target permanents you control. Return those cards to the battlefield under their owner's control at the beginning of the next end step. If a land enters this way, it enters tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILVER_SURFER_COSMIC_VOYAGER, "Silver Surfer, Cosmic Voyager", "{4}{U}{U}", &["Alien", "Hero"], 5, 5)
.legendary()
.with_keywords(&[Keyword::Flash, Keyword::Flying])
.with_ability(Ability::triggered(
    Trigger::this_enters(),
    vec![TargetSpec::permanent().you_control().other().any_number()],
    Effect::seq(vec![
        Effect::exile(Objects::EachTarget).named("exiled"),
        // Rule 603.7c: the exiled cards, fixed now.
        at_next_end_step(Effect::seq(vec![
            // Rules 614.1c / 614.12: judged as it would exist on the
            // battlefield, only for what those cards become.
            Effect::this_turn_only(StaticAbility::EntersTapped {
                filter: ObjectFilter::permanent().with_type(CardType::Land).became(Objects::named("exiled")),
            }),
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ])),
    ]),
).with_text("When Silver Surfer enters, exile any number of other target permanents you control. Return those cards to the battlefield under their owner's control at the beginning of the next end step. If a land enters this way, it enters tapped."))
}
