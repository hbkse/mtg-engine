use crate::helpers::*;
use crate::ids::ARCHIVIST_OF_GONDOR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Archivist of Gondor: When your commander deals combat damage to a player, if there is no monarch, you become the monarch.
// At the beginning of the monarch's end step, that player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCHIVIST_OF_GONDOR, "Archivist of Gondor", "{2}{U}", &["Human", "Advisor"], 2, 3)
.with_ability(Ability::triggered_if(Trigger::deals_damage(ObjectFilter::permanent().commander().owned_by(ControllerFilter::You), Some(true), DamageRecipient::Player(Who::Any)), Condition::no_monarch(), vec![], Effect::become_monarch(PlayerRef::Controller)).with_text("When your commander deals combat damage to a player, if there is no monarch, you become the monarch."))
.with_ability(Ability::triggered(
    // Rules 603.2 / 726.5: whose end step it is, checked only as it begins.
    Trigger::step_begins_of(Step::End, PlayerRef::Monarch), vec![], Effect::DrawCards { player: PlayerRef::Triggering, count: Amount::Fixed(1) }).with_text("At the beginning of the monarch's end step, that player draws a card."))
}
