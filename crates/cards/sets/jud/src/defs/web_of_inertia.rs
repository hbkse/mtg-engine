use crate::helpers::*;
use crate::ids::WEB_OF_INERTIA;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Web of Inertia: At the beginning of combat on each opponent's turn, that player may exile a card from their graveyard. If the player doesn't, creatures they control can't attack you this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WEB_OF_INERTIA, "Web of Inertia", "{2}{U}")
    .with_ability(Ability::triggered(Trigger::step_begins(Step::BeginningOfCombat, Who::Opponent), vec![], unless_paid(PlayerRef::Triggering, exiling_cards(PlayerRef::ThatPlayer, ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::ThatPlayer), 1), Effect::player_gets(PlayerRef::Controller, StaticAbility::Restriction { filter: ObjectFilter::creature().opponent_controls(), restriction: Restriction::cant_attack_player(Who::You) }))).with_text("At the beginning of combat on each opponent's turn, that player may exile a card from their graveyard. If the player doesn't, creatures they control can't attack you this turn."))
}
