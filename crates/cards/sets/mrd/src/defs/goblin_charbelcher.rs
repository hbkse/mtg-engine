use crate::helpers::*;
use crate::ids::GOBLIN_CHARBELCHER;
use mtg_engine_core::Name;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Goblin Charbelcher: {3}, {T}: Reveal cards from the top of your library until you reveal a land card. This artifact deals damage equal to the number of nonland cards revealed this way to any target. If the revealed land card was a Mountain, this artifact deals double that damage instead. Put the revealed cards on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    let revealed =
        || ObjectFilter::in_zone(FilterZone::Any).among(Objects::Called(Name::ALL_REVEALED));
    let nonland = || count(revealed().not_type(CardType::Land));
    CardDefinition::artifact(GOBLIN_CHARBELCHER, "Goblin Charbelcher", "{4}")
.with_ability(Ability::activated(vec![mana("{3}"), Cost::Tap], vec![TargetSpec::any_target()], Effect::seq(vec![
    Effect::RevealUntil { player: PlayerRef::Controller, filter: ObjectFilter::card_in_library().with_type(CardType::Land), destination: CardDestination::Stay, rest: RestDestination::Stay, count: None, choose: None },
    Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: Amount::IfElse {
        condition: Box::new(Condition::AmountAtLeast { amount: count(revealed().with_type(CardType::Land).subtype("Mountain")), n: 1 }),
        then: Box::new(Amount::Scaled(Box::new(nonland()), 2)), otherwise: Box::new(nonland()) } },
    Effect::PutIntoLibrary { what: Objects::Called(Name::ALL_REVEALED), position: LibraryPosition::BottomInAnyOrder },
])).with_text("{3}, {T}: Reveal cards from the top of your library until you reveal a land card. This artifact deals damage equal to the number of nonland cards revealed this way to any target. If the revealed land card was a Mountain, this artifact deals double that damage instead. Put the revealed cards on the bottom of your library in any order."))
}
