use crate::helpers::*;
use crate::ids::AVACYN_ANGEL_OF_HORROR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Avacyn, Angel of Horror: Flying, deathtouch
// Whenever Avacyn or another nontoken creature you control dies, return that card to the battlefield under your control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVACYN_ANGEL_OF_HORROR,
        "Avacyn, Angel of Horror",
        "{5}{B}{B}{B}",
        &["Angel"],
        8,
        8,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                creatures_you_control().other().token(false),
            ])),
            vec![],
            at_next_end_step(Effect::put_onto_battlefield(Objects::Triggering)),
        )
        .with_text("Whenever Avacyn or another nontoken creature you control dies, return that card to the battlefield under your control at the beginning of the next end step."),
    )
}
