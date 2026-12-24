use crate::helpers::*;
use crate::ids::LEGATE_LANIUS_CAESARS_ACE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Legate Lanius, Caesar's Ace: Decimate — When Legate Lanius enters, each opponent sacrifices a tenth of the creatures they control of their choice, rounded up.
// Whenever an opponent sacrifices a creature, put a +1/+1 counter on Legate Lanius.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LEGATE_LANIUS_CAESARS_ACE, "Legate Lanius, Caesar's Ace", "{2}{B}{R}", &["Human", "Soldier"], 2, 2).legendary().with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::PlayerSacrifices { player: PlayerRef::EachOpponent, filter: ObjectFilter::creature(), // Two players: the opponent's creatures.
count: Amount::DividedBy { of: Box::new(count(ObjectFilter::creature().opponent_controls())), divisor: 10, round_up: true } }).with_text("Decimate — When Legate Lanius enters, each opponent sacrifices a tenth of the creatures they control of their choice, rounded up.")).with_ability(Ability::triggered(Trigger::sacrificed(ObjectFilter::creature().opponent_controls()), vec![], plus_one_counter(Objects::This)).with_text("Whenever an opponent sacrifices a creature, put a +1/+1 counter on Legate Lanius."))
}
