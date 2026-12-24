use crate::helpers::*;
use crate::ids::REX_CYBER_HOUND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rex, Cyber-Hound: Whenever Rex deals combat damage to a player, they mill two cards and you get {E}{E} (two energy counters).
// Pay {E}{E}: Choose target creature card in a graveyard. Exile it with a brain counter on it. Activate only as a sorcery.
// Rex has all activated abilities of all cards in exile with brain counters on them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REX_CYBER_HOUND, "Rex, Cyber-Hound", "{1}{W}{U}", &["Robot", "Dog"], 2, 2).also_type(CardType::Artifact).legendary().with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], Effect::seq(vec![Effect::Mill { player: PlayerRef::Triggering, count: Amount::Fixed(2) }, Effect::energy(PlayerRef::Controller, 2)])).with_text("Whenever Rex deals combat damage to a player, they mill two cards and you get {E}{E} (two energy counters).")).with_ability(Ability::activated_sorcery(vec![Cost::PayEnergy(2)], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Creature))], Effect::seq(vec![Effect::exile(Objects::Target(0)).named("exiled"), put_counters(Objects::named("exiled"), named("brain"), 1)])).with_text("Pay {E}{E}: Choose target creature card in a graveyard. Exile it with a brain counter on it. Activate only as a sorcery."))// Rule 613.1f: an ability-adding effect.
 .with_ability(Ability::Static(StaticAbility::has_abilities_of(ObjectFilter::card_in_exile().with_counter(named("brain")), false)))
}
