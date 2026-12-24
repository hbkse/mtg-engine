use crate::ids::NEBELGAST_HERALD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nebelgast Herald: Flash
// Flying
// Whenever this creature or another Spirit you control enters, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEBELGAST_HERALD,
        "Nebelgast Herald",
        "{2}{U}",
        &["Spirit"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Spirit").you_control(),
            ])),
            vec![TargetSpec::creature().opponent_controls()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Whenever this creature or another Spirit you control enters, tap target creature an opponent controls."),
    )
}
