//! The initiative (rule 727).
//!
//! - 727.1 / 727.3: a designation at most one player has,
//!   `GameState::initiative`, none until an effect has a player take it.
//!   Cards write `Effect::take_the_initiative()`; [`take`] moves it.
//! - 727.2: its three inherent triggered abilities have no source and are
//!   controlled by the player who had the initiative as they triggered:
//!   [`inherent_triggers`], one of the extension points in `mechanics`.
//!   They venture into Undercity (701.49d, `mechanics::dungeon`).
//! - 727.4 (its player leaves the game) can't matter with two players: the
//!   game is over.
//! - 727.5: taking it again fires `GameEvent::TookInitiative` again, so the
//!   last of the three triggers.
//! - "If you have the initiative" is `Condition::you_have_the_initiative()`,
//!   and "the player who has the initiative" `PlayerRef::WithInitiative`.

use super::InherentTrigger;
use crate::card::CardType;
use crate::effect::{Condition, Effect, PlayerRef};
use crate::event::GameEvent;
use crate::i18n::msg;
use crate::ids::PlayerId;
use crate::state::GameState;
use crate::turn::Step;

const NAME: &str = "The Initiative";

impl Effect {
    /// "You take the initiative" (rule 727.1).
    pub fn take_the_initiative() -> Effect {
        Effect::TakeInitiative(PlayerRef::Controller)
    }
}

impl Condition {
    /// "If you have the initiative" (rule 727.1).
    pub fn you_have_the_initiative() -> Condition {
        Condition::SamePlayer(PlayerRef::Controller, PlayerRef::WithInitiative)
    }
}

/// Rules 727.3 / 727.5: `player` takes the initiative, and whoever had it
/// no longer does.
pub(crate) fn take(s: &mut GameState, player: PlayerId) {
    if !s.player(player).in_game() {
        return;
    }
    s.initiative = Some(player);
    s.log(msg!("log-takes-initiative", player = s.player_arg(player)));
    crate::engine::triggers::fire(s, GameEvent::TookInitiative { player });
}

/// Rule 727.2: the initiative's abilities that trigger on `event`.
pub(crate) fn inherent_triggers(s: &GameState, event: &GameEvent) -> Vec<InherentTrigger> {
    let Some(holder) = s.initiative else {
        return vec![];
    };
    let ability = |text, effect, player| InherentTrigger {
        controller: holder,
        name: NAME,
        text,
        effect,
        object: None,
        player: Some(player),
    };
    match event {
        GameEvent::StepBegan {
            step: Step::Upkeep,
            player,
        } if *player == holder => vec![ability(
            "At the beginning of the upkeep of the player who has the initiative, that player ventures into Undercity.",
            Effect::VentureIntoUndercity,
            holder,
        )],
        GameEvent::TookInitiative { player } => vec![ability(
            "Whenever a player takes the initiative, that player ventures into Undercity.",
            Effect::VentureIntoUndercity,
            *player,
        )],
        // Once for each player whose creatures dealt it the damage, all of
        // them at the same time (603.2c).
        GameEvent::RecipientDealtDamage {
            player: Some(dealt),
            combat: true,
            sources,
            ..
        } if *dealt == holder => {
            let mut controllers: Vec<PlayerId> = vec![];
            for source in sources {
                // Rule 608.2h: as it last existed, if the damage's results
                // already moved it.
                let creature = s
                    .characteristics_arc(*source)
                    .or_else(|| s.last_known.get(source).map(|o| o.card.clone()))
                    .is_some_and(|c| c.has_type(CardType::Creature));
                if let Some(o) = s.last_known_object(*source)
                    && creature
                    && !controllers.contains(&o.controller)
                {
                    controllers.push(o.controller);
                }
            }
            controllers
                .into_iter()
                .map(|p| {
                    ability(
                        "Whenever one or more creatures a player controls deal combat damage to the player who has the initiative, the controller of those creatures takes the initiative.",
                        Effect::TakeInitiative(PlayerRef::Triggering),
                        p,
                    )
                })
                .collect()
        }
        _ => vec![],
    }
}
