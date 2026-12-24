use crate::ids::SHARKEY_TYRANT_OF_THE_SHIRE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Sharkey, Tyrant of the Shire: Activated abilities of lands your opponents control can't be activated unless they're mana abilities.
// Sharkey has all activated abilities of lands your opponents control except mana abilities.
// Mana of any type can be spent to activate Sharkey's abilities.
pub fn card() -> CardDefinition {
    let their_lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .opponent_controls()
    };
    CardDefinition::creature(
        SHARKEY_TYRANT_OF_THE_SHIRE,
        "Sharkey, Tyrant of the Shire",
        "{2}{U}{B}",
        &["Avatar", "Rogue"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(
        StaticAbility::cant_be_activated(their_lands()).except_mana_abilities(),
    ))
    .with_ability(Ability::Static(StaticAbility::has_nonmana_abilities_of(
        their_lands(),
    )))
    .with_ability(Ability::Static(
        StaticAbility::any_type_of_mana_for_abilities_of(ObjectFilter::attached_self()),
    ))
}
