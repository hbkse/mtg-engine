use crate::helpers::*;
use crate::ids::LIEUTENANT_HIKARU_SULU;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lieutenant Hikaru Sulu: Whenever Lieutenant Sulu becomes tapped, he explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
// {2}{U}: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIEUTENANT_HIKARU_SULU, "Lieutenant Hikaru Sulu", "{2}{G}", &["Human", "Pilot"], 3, 3)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::explore(),
        )
        .with_text("Whenever Lieutenant Sulu becomes tapped, he explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)"),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{2}{U}: Target creature can't be blocked this turn."),
    )
}
