use crate::helpers::*;
use crate::ids::GOBLIN_LACKEY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Goblin Lackey: Whenever this creature deals damage to a player, you may put a Goblin permanent card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_LACKEY, "Goblin Lackey", "{R}", &["Goblin"], 1, 1)
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::attached_self(), None, DamageRecipient::Player(Who::Any)), vec![], Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::HandOf(PlayerRef::Controller), filter: permanent_card(FilterZone::Hand).subtype("Goblin"), min: 0, max: 1, destination: CardDestination::Battlefield, rest: RestDestination::Stay, together: vec![] }).with_text("Whenever this creature deals damage to a player, you may put a Goblin permanent card from your hand onto the battlefield."))
}
