use crate::helpers::*;
use crate::ids::NEZUMI_SHORTFANG_STABWHISKER_THE_ODIOUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Nezumi Shortfang: {1}{B}, {T}: Target opponent discards a card. Then if that player has no cards in hand, flip this creature.
// // Stabwhisker the Odious: At the beginning of each opponent's upkeep, that player loses 1 life for each card fewer than three in their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEZUMI_SHORTFANG_STABWHISKER_THE_ODIOUS, "Nezumi Shortfang", "{1}{B}", &["Rat", "Rogue"], 1, 1)
.with_ability(Ability::activated(vec![mana("{1}{B}"), Cost::Tap], vec![TargetSpec::opponent()], Effect::seq(vec![
    discard_for(1, PlayerRef::Target(0)),
    Effect::when(Condition::AmountEquals { amount: count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0))), n: 0 }, Effect::Flip(Objects::This)),
])).with_text("{1}{B}, {T}: Target opponent discards a card. Then if that player has no cards in hand, flip this creature."))
.flips_into(CardDefinition::creature(NEZUMI_SHORTFANG_STABWHISKER_THE_ODIOUS, "Stabwhisker the Odious", "", &["Rat", "Shaman"], 3, 3)
.legendary()
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Opponent), vec![], Effect::LoseLife { player: PlayerRef::Triggering, amount: Amount::at_least_zero(Amount::Minus(Box::new(Amount::Fixed(3)), Box::new(count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer))))) }).with_text("At the beginning of each opponent's upkeep, that player loses 1 life for each card fewer than three in their hand.")))
}
