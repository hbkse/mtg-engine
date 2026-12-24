use crate::helpers::*;
use crate::ids::THOUGHT_PRISON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Aggregate;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::SharedQuality;
use mtg_engine_core::target::TargetSpec;

// Thought Prison: Imprint — When this artifact enters, you may have target player reveal their hand. If you do, choose a nonland card from it and exile that card.
// Whenever a player casts a spell that shares a color or mana value with the exiled card, this artifact deals 2 damage to that player.
pub fn card() -> CardDefinition {
    let imprinted = || ObjectFilter::card_in_exile().exiled_with_source();
    CardDefinition::artifact(THOUGHT_PRISON, "Thought Prison", "{5}")
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::player()], Effect::Optional { effect: Box::new(Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::HandOf(PlayerRef::Target(0)), filter: ObjectFilter::card_in_hand().not_type(CardType::Land), min: 1, max: 1, destination: CardDestination::ExileWithSource, rest: RestDestination::Stay, together: vec![] }) }).with_text("Imprint — When this artifact enters, you may have target player reveal their hand. If you do, choose a nonland card from it and exile that card."))
.with_ability(Ability::triggered(Trigger::casts(Who::Any, ObjectFilter::spell().any_of(vec![
    ObjectFilter::spell().shares(SharedQuality::Color, imprinted()),
    // With no card exiled there's no mana value to share.
    ObjectFilter::spell().mana_value_amount(Amount::IfElse { condition: Box::new(Condition::AmountAtLeast { amount: count(imprinted()), n: 1 }), then: Box::new(Amount::Aggregate { over: Objects::Matching(imprinted()), what: Aggregate::TotalManaValue }), otherwise: Box::new(Amount::Fixed(-1)) }),
])), vec![], Effect::damage(2, DamageTo::Players(PlayerRef::Triggering))).with_text("Whenever a player casts a spell that shares a color or mana value with the exiled card, this artifact deals 2 damage to that player."))
}
