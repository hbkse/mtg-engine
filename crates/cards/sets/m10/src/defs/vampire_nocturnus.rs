use crate::helpers::*;
use crate::ids::VAMPIRE_NOCTURNUS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Vampire Nocturnus: Play with the top card of your library revealed.
// As long as the top card of your library is black, this creature and other Vampire creatures you control get +2/+1 and have flying.
pub fn card() -> CardDefinition {
    let top_is_black = || Condition::AmountAtLeast {
        amount: count(
            ObjectFilter::card_in_library()
                .you_control()
                .top_of_library()
                .color(Color::Black),
        ),
        n: 1,
    };
    // "This creature and other Vampire creatures you control".
    let affected = || {
        ObjectFilter::creature().you_control().any_of(vec![
            ObjectFilter::attached_self(),
            ObjectFilter::creature().subtype("Vampire"),
        ])
    };
    CardDefinition::creature(
        VAMPIRE_NOCTURNUS,
        "Vampire Nocturnus",
        "{1}{B}{B}{B}",
        &["Vampire"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::PlayWithTopCardRevealed))
    .with_ability(Ability::as_long_as(
        top_is_black(),
        StaticAbility::ModifyPowerToughness {
            filter: affected(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(Ability::as_long_as(
        top_is_black(),
        StaticAbility::GrantAbility {
            filter: affected(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
