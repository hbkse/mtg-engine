use crate::helpers::*;
use crate::ids::ENDURING_VITALITY;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};

// Enduring Vitality: Vigilance
// Creatures you control have "{T}: Add one mana of any color."
// When Enduring Vitality dies, if it was a creature, return it to the battlefield under its owner's control. It's an enchantment. (It's not a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENDURING_VITALITY,
        "Enduring Vitality",
        "{1}{G}{G}",
        &["Elk", "Glimmer"],
        3,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Vigilance])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control(),
        ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
    }))
    .with_ability(enduring_return(
        "When Enduring Vitality dies, if it was a creature, return it to the battlefield under its owner's control. It's an enchantment.",
    ))
}
