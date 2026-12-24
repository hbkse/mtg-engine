use crate::helpers::*;
use crate::ids::IRON_MAN_ARMORED_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Iron Man, Armored Avenger: Flying
// Whenever you draw a card, put a +1/+1 counter on target creature.
// Whenever Iron Man attacks, other attacking modified creatures gain flying until end of turn. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRON_MAN_ARMORED_AVENGER, "Iron Man, Armored Avenger", "{3}{U}", &["Human", "Hero"], 2, 2)
.also_type(CardType::Artifact)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::draws(Who::You, None), vec![TargetSpec::creature()], plus_one_counter(Objects::Target(0))).with_text("Whenever you draw a card, put a +1/+1 counter on target creature."))
.with_ability(Ability::triggered(
    Trigger::this_attacks(),
    vec![],
    Effect::gain_keyword(Objects::Matching(ObjectFilter::creature().attacking().modified(true).other()), Keyword::Flying),
).with_text("Whenever Iron Man attacks, other attacking modified creatures gain flying until end of turn."))
}
