use crate::helpers::*;
use crate::ids::HALL_OF_THE_BANDIT_LORD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaRider;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Hall of the Bandit Lord: Hall of the Bandit Lord enters tapped.
// {T}, Pay 3 life: Add {C}. If that mana is spent on a creature spell, it gains haste.
pub fn card() -> CardDefinition {
    CardDefinition::land(HALL_OF_THE_BANDIT_LORD, "Hall of the Bandit Lord")
.legendary()
.with_ability(Ability::enters_tapped())
.with_ability(mana_ability(vec![Cost::Tap, Cost::PayLife(3)], Effect::ProduceMana { mana: ManaProduce::Fixed(vec![ManaType::Colorless]), restriction: None, rider: Some(ManaRider::SpellGainsKeyword { spells: ObjectFilter::spell().with_type(CardType::Creature), keyword: Keyword::Haste, lasts: true }), persistent: false }).with_text("{T}, Pay 3 life: Add {C}. If that mana is spent on a creature spell, it gains haste."))
}
