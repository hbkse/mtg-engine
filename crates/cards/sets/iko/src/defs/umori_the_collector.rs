use crate::ids::UMORI_THE_COLLECTOR;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mechanics::companion::CompanionCondition;
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality, Together};

// Umori, the Collector: Companion — Each nonland card in your starting deck shares a card type. (If this card is your chosen companion, you may put it into your hand from outside the game for {3} as a sorcery.)
// As Umori enters, choose a card type.
// Spells you cast of the chosen type cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UMORI_THE_COLLECTOR,
        "Umori, the Collector",
        "{2}{B/G}{B/G}",
        &["Ooze"],
        4,
        5,
    )
    .legendary()
    .with_ability(Ability::companion(CompanionCondition::Together {
        cards: ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
        together: Together::Share(SharedQuality::CardType),
    }))
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CardType))
    .with_ability(Ability::Static(StaticAbility::CostReductionBy {
        spells: ObjectFilter::spell().you_control().chosen_card_type(),
        amount: Amount::Fixed(1),
    }))
}
