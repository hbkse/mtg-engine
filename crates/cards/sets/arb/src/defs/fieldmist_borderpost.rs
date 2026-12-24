use crate::helpers::*;
use crate::ids::FIELDMIST_BORDERPOST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Fieldmist Borderpost: You may pay {1} and return a basic land you control to its owner's hand rather than pay this spell's mana cost.
// This artifact enters tapped.
// {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FIELDMIST_BORDERPOST, "Fieldmist Borderpost", "{1}{W}{U}")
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
            ManaType::White,
            ManaType::Blue,
        ]))
}
