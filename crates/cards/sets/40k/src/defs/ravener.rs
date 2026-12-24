use crate::ids::RAVENER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Ravener: Flash
// Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when it enters.)
// When this creature enters, target creature attacks target opponent this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAVENER, "Ravener", "{X}{G}{U}", &["Tyranid"], 0, 0)
        .with_keywords(&[Keyword::Flash])
        .ravenous()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature(), TargetSpec::opponent()],
                // Rule 508.1d: a requirement to attack that player. For the
                // targeted player, so none if they're an illegal target by
                // then (608.2b).
                Effect::ForEachPlayer {
                    players: PlayerRef::Target(1),
                    effect: Box::new(Effect::restrict(Objects::Target(0), Restriction::AttacksPlayerIfAble(Who::Opponent))),
                },
            )
            .with_text("When this creature enters, target creature attacks target opponent this turn if able."),
        )
}
