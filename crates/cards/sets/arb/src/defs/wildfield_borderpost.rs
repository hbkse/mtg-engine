use crate::helpers::*;
use crate::ids::WILDFIELD_BORDERPOST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Wildfield Borderpost: You may pay {1} and return a basic land you control to its owner's hand rather than pay this spell's mana cost.
// This artifact enters tapped.
// {T}: Add {G} or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WILDFIELD_BORDERPOST, "Wildfield Borderpost", "{1}{G}{W}")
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
            ManaType::Green,
            ManaType::White,
        ]))
}
