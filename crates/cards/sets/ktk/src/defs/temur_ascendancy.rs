use crate::helpers::*;
use crate::ids::TEMUR_ASCENDANCY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Temur Ascendancy: Creatures you control have haste.
// Whenever a creature you control with power 4 or greater enters, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TEMUR_ASCENDANCY, "Temur Ascendancy", "{G}{U}{R}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control(),
            ability: Box::new(Ability::Keyword(Keyword::Haste)),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().min_power(4)),
                vec![],
                Effect::Optional { effect: Box::new(Effect::draw(1)) },
            )
            .with_text("Whenever a creature you control with power 4 or greater enters, you may draw a card."),
        )
}
