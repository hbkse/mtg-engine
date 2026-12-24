use crate::helpers::*;
use crate::ids::IDENTITY_THIEF;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Identity Thief: Whenever this creature attacks, you may exile another target nontoken creature. If you do, this creature becomes a copy of that creature until end of turn. Return the exiled card to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IDENTITY_THIEF,
        "Identity Thief",
        "{2}{U}{U}",
        &["Shapeshifter"],
        0,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().token(false).other(),
            )],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // Rules 603.7c / 400.7j: the exiled card, fixed now.
                    at_next_end_step(Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                    Effect::BecomeCopy {
                        what: Objects::This,
                        of: Objects::named("exiled"),
                        except: CopyExceptions::default(),
                        keep_this_ability: false,
                        until_end_of_turn: true,
                    },
                ])),
            },
        )
        .with_text("Whenever this creature attacks, you may exile another target nontoken creature. If you do, this creature becomes a copy of that creature until end of turn. Return the exiled card to the battlefield under its owner's control at the beginning of the next end step."),
    )
}
