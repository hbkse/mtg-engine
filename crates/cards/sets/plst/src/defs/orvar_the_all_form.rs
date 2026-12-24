use crate::helpers::*;
use crate::ids::ORVAR_THE_ALL_FORM;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword::Changeling, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Orvar, the All-Form: Changeling
// Whenever you cast an instant or sorcery spell, if it targets one or more other permanents you control, create a token that's a copy of one of those permanents.
// When a spell or ability an opponent controls causes you to discard this card, create a token that's a copy of target permanent.
pub fn card() -> CardDefinition {
    let targeted = || {
        ObjectFilter::permanent()
            .you_control()
            .other()
            .targeted_by(Objects::Triggering)
    };
    CardDefinition::creature(
        ORVAR_THE_ALL_FORM,
        "Orvar, the All-Form",
        "{3}{U}",
        &["Shapeshifter"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Changeling])
    .with_ability(
        Ability::triggered_if(
            Trigger::casts(Who::You, instant_or_sorcery_spell()),
            Condition::AmountAtLeast {
                amount: count(targeted()),
                n: 1,
            },
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    add_to_chosen: false,
                    chooser: PlayerRef::Controller,
                    filter: targeted(),
                    count: mtg_engine_core::effect::Amount::Fixed(1),
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }.named("chosen"),
                token_copy(Objects::named("chosen"), CopyExceptions::default()),
            ]),
        )
        .with_text("Whenever you cast an instant or sorcery spell, if it targets one or more other permanents you control, create a token that's a copy of one of those permanents."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::DiscardThisCausedBy(Who::Opponent),
            vec![TargetSpec::object(ObjectFilter::permanent())],
            token_copy(Objects::Target(0), CopyExceptions::default()),
        )
        .with_text("When a spell or ability an opponent controls causes you to discard this card, create a token that's a copy of target permanent."),
    )
}
