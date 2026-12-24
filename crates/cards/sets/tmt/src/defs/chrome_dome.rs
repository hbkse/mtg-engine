use crate::helpers::*;
use crate::ids::CHROME_DOME;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Chrome Dome: Other artifact creatures you control get +1/+0.
// {5}: Create a token that's a copy of another target artifact you control. That token gains haste. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHROME_DOME, "Chrome Dome", "{2}", &["Robot", "Ninja"], 1, 3)
        .also_type(CardType::Artifact)
        .with_ability(Ability::anthem(
            ObjectFilter::creature()
                .with(Predicate::Type(vec![CardType::Artifact]))
                .you_control()
                .other(),
            1,
            0,
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{5}")],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other(),
                )],
                Effect::seq(vec![
                    Effect::CreateTokenCopies {
                        attached_to: None,
                        tapped: false,
                        of: Objects::Target(0),
                        count: 1.into(),
                        extra: vec![],
                        extra_subtypes: vec![],
                        player: None,
                        except: Default::default(),
}.named("created"),
                    // No duration: it has haste for as long as it's on the
                    // battlefield (rule 611.2a).
                    Effect::Continuous {
                        what: Objects::named("created"),
                        kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                            Keyword::Haste,
                        ))),
                        until_end_of_turn: false,
                    },
                    // Rule 603.7c.
                    at_next_end_step(Effect::sacrifice(Objects::named("created"))),
                ]),
            )
            .with_text("{5}: Create a token that's a copy of another target artifact you control. That token gains haste. Sacrifice it at the beginning of the next end step."),
        )
}
