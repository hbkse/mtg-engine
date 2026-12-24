use crate::ids::AYUMI_THE_LAST_VISITOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::target::ObjectFilter;

// Ayumi, the Last Visitor: Legendary landwalk (This creature can't be blocked as long as defending player controls a legendary land.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AYUMI_THE_LAST_VISITOR,
        "Ayumi, the Last Visitor",
        "{3}{G}{G}",
        &["Spirit"],
        7,
        3,
    )
    .legendary()
    .with_ability(Ability::landwalk(
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .supertype(Supertype::Legendary),
    ))
}
