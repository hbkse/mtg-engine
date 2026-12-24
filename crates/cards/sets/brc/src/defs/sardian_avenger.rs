use crate::helpers::*;
use crate::ids::SARDIAN_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sardian Avenger: First strike, trample
// Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of artifacts your opponents control.
// Whenever an artifact an opponent controls is put into a graveyard from the battlefield, this creature deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SARDIAN_AVENGER, "Sardian Avenger", "{1}{R}", &["Goblin", "Warrior"], 1, 1)
.with_keywords(&[Keyword::FirstStrike, Keyword::Trample])
.with_ability(Ability::triggered(
    Trigger::this_attacks(),
    vec![],
    Effect::Pump {
        what: Objects::This,
        power: count(ObjectFilter::permanent().with_type(CardType::Artifact).opponent_controls()),
        toughness: Amount::Fixed(0),
    },
).with_text("Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of artifacts your opponents control."))
.with_ability(Ability::triggered(
    Trigger::put_into_graveyard_from(ObjectFilter::permanent().with_type(CardType::Artifact).opponent_controls(), FilterZone::Battlefield),
    vec![],
    Effect::damage(1, PlayerRef::ControllerOf(That::Triggering)),
).with_text("Whenever an artifact an opponent controls is put into a graveyard from the battlefield, this creature deals 1 damage to that player."))
}
