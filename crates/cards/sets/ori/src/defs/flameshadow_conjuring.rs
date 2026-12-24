use crate::helpers::*;
use crate::ids::FLAMESHADOW_CONJURING;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::state::{ContinuousEffectKind, DelayedAt};

// Flameshadow Conjuring: Whenever a nontoken creature you control enters, you may pay {R}. If you do, create a token that's a copy of that creature. That token gains haste. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FLAMESHADOW_CONJURING, "Flameshadow Conjuring", "{3}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().token(false)),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{R}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        // Rule 707.2: a copy of the entering creature.
                        Effect::CreateTokenCopies {
                            attached_to: None,
                            tapped: false,
                            of: Objects::Triggering,
                            count: 1.into(),
                            extra: vec![],
                            extra_subtypes: vec![],
                            player: None,
                            except: Default::default(),
}.named("created"),
                        // Rule 603.7c: the delayed ability refers to every
                        // token created (two with a token doubler).
                        Effect::delayed(DelayedAt::NextEndStep, Effect::exile(Objects::named("created"))),
                        Effect::Continuous {
                            what: Objects::named("created"),
                            kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                                Haste,
                            ))),
                            until_end_of_turn: false,
                        },
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("Whenever a nontoken creature you control enters, you may pay {R}. If you do, create a token that's a copy of that creature. That token gains haste. Exile it at the beginning of the next end step."),
        )
}
