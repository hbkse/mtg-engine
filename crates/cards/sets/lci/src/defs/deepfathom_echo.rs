use crate::helpers::*;
use crate::ids::DEEPFATHOM_ECHO;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// Deepfathom Echo: At the beginning of combat on your turn, this creature explores. Then you may have it become a copy of another creature you control until end of turn. (To have this creature explore, reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPFATHOM_ECHO,
        "Deepfathom Echo",
        "{2}{G}{U}",
        &["Merfolk", "Spirit"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::explore(),
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            creatures_you_control().other(),
                            1,
                        ).named("chosen"),
                        Effect::BecomeCopy {
                            what: Objects::This,
                            of: Objects::named("chosen"),
                            except: Default::default(),
                            keep_this_ability: false,
                            until_end_of_turn: true,
                        },
                    ])),
                },
            ]),
        )
        .with_text("At the beginning of combat on your turn, this creature explores. Then you may have it become a copy of another creature you control until end of turn."),
    )
}
