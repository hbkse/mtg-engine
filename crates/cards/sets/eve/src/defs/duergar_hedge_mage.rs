use crate::helpers::*;
use crate::ids::DUERGAR_HEDGE_MAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Duergar Hedge-Mage: When this creature enters, if you control two or more Mountains, you may destroy target artifact.
// When this creature enters, if you control two or more Plains, you may destroy target enchantment.
pub fn card() -> CardDefinition {
    let lands = |subtype: &str| {
        control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .subtype(subtype),
            2,
        )
    };
    CardDefinition::creature(DUERGAR_HEDGE_MAGE, "Duergar Hedge-Mage", "{2}{R/W}", &["Dwarf", "Shaman"], 2, 2)
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                lands("Mountain"),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                },
            )
            .with_text("When this creature enters, if you control two or more Mountains, you may destroy target artifact."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                lands("Plains"),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                },
            )
            .with_text("When this creature enters, if you control two or more Plains, you may destroy target enchantment."),
        )
}
