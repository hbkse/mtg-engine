use crate::ids::CONVALESCENT_CARE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Convalescent Care: At the beginning of your upkeep, if you have 5 or less life, you gain 3 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CONVALESCENT_CARE, "Convalescent Care", "{1}{W}{W}").with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::LifeOf(PlayerRef::Controller),
                n: 6,
            })),
            vec![],
            Effect::seq(vec![Effect::gain_life(3), Effect::draw(1)]),
        )
        .with_text("At the beginning of your upkeep, if you have 5 or less life, you gain 3 life and draw a card."),
    )
}
