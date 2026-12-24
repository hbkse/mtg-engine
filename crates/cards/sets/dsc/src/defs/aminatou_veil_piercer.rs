use crate::helpers::*;
use crate::ids::AMINATOU_VEIL_PIERCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aminatou, Veil Piercer: At the beginning of your upkeep, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// Each enchantment card in your hand has miracle. Its miracle cost is equal to its mana cost reduced by {4}. (You may cast a card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMINATOU_VEIL_PIERCER,
        "Aminatou, Veil Piercer",
        "{1}{W}{U}{B}",
        &["Human", "Wizard"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(Trigger::your_upkeep(), vec![], Effect::surveil(2)).with_text(
            "At the beginning of your upkeep, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)",
        ),
    )
    // Rule 613.1f: a granted miracle, its cost judged for the half or face
    // cast.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::card_in_hand()
            .you_own()
            .with_type(CardType::Enchantment),
        ability: Box::new(Ability::Miracle(KeywordCost::ItsManaCostLess(4))),
    }))
}
