use crate::ids::COLOSSAL_CLONE_MASTER;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Colossal Clone Master: Strange new worlds — You may have this creature enter as a copy of any creature on the battlefield, except it isn't legendary and it has "This creature's power and toughness are each equal to the number of differently named lands you control."
pub fn card() -> CardDefinition {
    let names = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: Aggregate::DistinctNames,
    };

    CardDefinition::creature(
        COLOSSAL_CLONE_MASTER,
        "Colossal Clone Master",
        "{5}{U}",
        &["Giant"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            not_legendary: true,
            // Rules 707.9a, 604.3a: a characteristic-defining ability of the copy.
            add_abilities: vec![Ability::Static(
                StaticAbility::CharacteristicPowerToughness {
                    power: names(),
                    toughness: names(),
                },
            )],
            ..Default::default()
        },
        then: None,
    }))
}
