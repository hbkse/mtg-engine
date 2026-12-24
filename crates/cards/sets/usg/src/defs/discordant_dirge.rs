use crate::helpers::*;
use crate::ids::DISCORDANT_DIRGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Discordant Dirge: At the beginning of your upkeep, you may put a verse counter on this enchantment.
// {B}, Sacrifice this enchantment: Look at target opponent's hand and choose up to X cards from it, where X is the number of verse counters on this enchantment. That player discards those cards.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::enchantment(DISCORDANT_DIRGE, "Discordant Dirge", "{3}{B}{B}")
.with_ability(may_add_counter_each_upkeep("verse", "At the beginning of your upkeep, you may put a verse counter on this enchantment."))
.with_ability(Ability::activated(vec![mana("{B}"), Cost::SacrificeThis], vec![TargetSpec::opponent()], Effect::seq(vec![Effect::LookAt { what: Objects::Matching(hand()), player: PlayerRef::Controller }, Effect::ChooseObjects { chooser: PlayerRef::Controller, filter: hand(), count: counters_on_this(named("verse")), add_to_chosen: false, per_type: false, up_to: true, together: vec![] }.named("chosen"), Effect::DiscardObjects(Objects::named("chosen"))])).with_text("{B}, Sacrifice this enchantment: Look at target opponent's hand and choose up to X cards from it, where X is the number of verse counters on this enchantment. That player discards those cards."))
}
