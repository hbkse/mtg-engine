use crate::helpers::*;
use crate::ids::MAGNIGOTH_TREEFOLK;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Magnigoth Treefolk: Domain — For each basic land type among lands you control, this creature has landwalk of that type. (It can't be blocked as long as defending player controls a land of that type.)
pub fn card() -> CardDefinition {
    [
        Keyword::Plainswalk,
        Keyword::Islandwalk,
        Keyword::Swampwalk,
        Keyword::Mountainwalk,
        Keyword::Forestwalk,
    ]
    .into_iter()
    .fold(
        CardDefinition::creature(
            MAGNIGOTH_TREEFOLK,
            "Magnigoth Treefolk",
            "{4}{G}",
            &["Treefolk"],
            2,
            6,
        ),
        |card, landwalk| {
            let land = ObjectFilter::permanent()
                .with_type(CardType::Land)
                .subtype(landwalk.landwalk_type().unwrap())
                .you_control();
            card.with_ability(Ability::as_long_as(
                Condition::AmountAtLeast {
                    amount: count(land),
                    n: 1,
                },
                StaticAbility::GrantAbility {
                    filter: ObjectFilter::attached_self(),
                    ability: Box::new(Ability::Keyword(landwalk)),
                },
            ))
        },
    )
}
