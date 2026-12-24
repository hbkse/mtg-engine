use crate::helpers::*;
use crate::ids::VEINFIRE_BORDERPOST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Veinfire Borderpost: You may pay {1} and return a basic land you control to its owner's hand rather than pay this spell's mana cost.
// This artifact enters tapped.
// {T}: Add {B} or {R}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VEINFIRE_BORDERPOST, "Veinfire Borderpost", "{1}{B}{R}")
        .with_ability(Ability::AlternativeCost {
            cost: cost("{1}"),
            condition: None,
            additional: vec![Cost::ReturnMatching {
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic)
                    .you_control(),
                count: 1,
            }],
            spend_only_mana_from: None,
        })
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::Black,
            ManaType::Red,
        ]))
}
