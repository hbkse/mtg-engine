use crate::helpers::*;
use crate::ids::XANDE_DARK_MAGE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Xande, Dark Mage: Menace (This creature can't be blocked except by two or more creatures.)
// Xande gets +1/+1 for each noncreature, nonland card in your graveyard.
pub fn card() -> CardDefinition {
    let cards = || {
        count(
            ObjectFilter::card_in_graveyard()
                .you_control()
                .not_type(CardType::Creature)
                .not_type(CardType::Land),
        )
    };
    CardDefinition::creature(
        XANDE_DARK_MAGE,
        "Xande, Dark Mage",
        "{2}{U}{B}",
        &["Human", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Menace])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: cards(),
        toughness: cards(),
    }))
}
