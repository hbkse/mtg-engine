use crate::helpers::*;
use crate::ids::AVATAR_KYOSHI_EARTHBENDER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Avatar Kyoshi, Earthbender: During your turn, Avatar Kyoshi has hexproof.
// At the beginning of combat on your turn, earthbend 8, then untap that land. (Target land you control becomes a 0/0 creature with haste that's still a land. Put eight +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVATAR_KYOSHI_EARTHBENDER,
        "Avatar Kyoshi, Earthbender",
        "{5}{G}{G}{G}",
        &["Human", "Avatar"],
        6,
        6,
    )
    .legendary()
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![land_you_control()],
            Effect::seq(vec![
                Effect::earthbend(0, 8),
                Effect::Untap(Objects::Target(0)),
            ]),
        )
        .with_text("At the beginning of combat on your turn, earthbend 8, then untap that land."),
    )
}
