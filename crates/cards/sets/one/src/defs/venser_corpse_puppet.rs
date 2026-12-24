use crate::helpers::*;
use crate::ids::VENSER_CORPSE_PUPPET;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Venser, Corpse Puppet: Lifelink, toxic 1
// Whenever you proliferate, choose one —
// • If you don't control a creature named The Hollow Sentinel, create The Hollow Sentinel, a legendary 3/3 colorless Phyrexian Golem artifact creature token.
// • Target artifact creature you control gains flying and lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENSER_CORPSE_PUPPET,
        "Venser, Corpse Puppet",
        "{U}{B}",
        &["Phyrexian", "Zombie", "Wizard"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::toxic(1))
    .with_ability(
        Ability::triggered_modal(
            Trigger::proliferates(Who::You),
            None,
            vec![
                (
                    vec![],
                    Effect::when(
                        Condition::Not(Box::new(you_control_one(
                            ObjectFilter::creature().named("The Hollow Sentinel").you_control(),
                        ))),
                        Effect::create_tokens(token("one", token_ids::THE_HOLLOW_SENTINEL), 1),
                    ),
                ),
                (
                    vec![TargetSpec::object(
                        // An artifact creature: both types (`with_type` would be "or").
                        creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
                    )],
                    Effect::seq(vec![
                        Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                        Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                    ]),
                ),
            ],
            false,
        )
        .with_text("Whenever you proliferate, choose one —\n• If you don't control a creature named The Hollow Sentinel, create The Hollow Sentinel, a legendary 3/3 colorless Phyrexian Golem artifact creature token.\n• Target artifact creature you control gains flying and lifelink until end of turn."),
    )
}
