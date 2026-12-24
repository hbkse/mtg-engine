use crate::helpers::*;
use crate::ids::PALADIN_ELIZABETH_TAGGERDY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Paladin Elizabeth Taggerdy: Battalion — Whenever Paladin Elizabeth Taggerdy and at least two other creatures attack, draw a card, then you may put a creature card with mana value X or less from your hand onto the battlefield tapped and attacking, where X is Paladin Elizabeth Taggerdy's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PALADIN_ELIZABETH_TAGGERDY, "Paladin Elizabeth Taggerdy", "{1}{R}{W}", &["Human", "Knight"], 3, 2).legendary().with_ability(Ability::triggered(battalion(), vec![], Effect::seq(vec![ Effect::draw(1),
 // "You may": choosing none puts nothing onto the battlefield.
 Effect::ChooseObjects { chooser: PlayerRef::Controller, filter: ObjectFilter::card_in_hand().you_own().with_type(CardType::Creature).max_mana_value_amount(// Rule 608.2h: her power as it last existed, once she's gone.
 Amount::Quantity { of: Objects::This, what: Quantity::Power }), count: Amount::Fixed(1), add_to_chosen: false, per_type: false, up_to: true, together: vec![] }.named("chosen"),
 Effect::PutOntoBattlefield { what: Objects::named("chosen"), owner_controls: false, tapped: true, counters: vec![], under: None, attached_to: None }.named("entered"),
 // Rule 508.4: it enters attacking; it was never declared as an attacker.
 Effect::PutIntoCombatAttacking(Objects::named("entered")) ])).with_text("Battalion — Whenever Paladin Elizabeth Taggerdy and at least two other creatures attack, draw a card, then you may put a creature card with mana value X or less from your hand onto the battlefield tapped and attacking, where X is Paladin Elizabeth Taggerdy's power."))
}
