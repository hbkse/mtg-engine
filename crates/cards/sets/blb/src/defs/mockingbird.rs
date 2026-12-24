use crate::ids::MOCKINGBIRD;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Mockingbird: Flying
// You may have this creature enter as a copy of any creature on the battlefield with mana value less than or equal to the amount of mana spent to cast this creature, except it's a Bird in addition to its other types and it has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOCKINGBIRD,
        "Mockingbird",
        "{X}{U}",
        &["Bird", "Bard"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature().max_mana_value_amount(Amount::Quantity {
            of: Objects::This,
            what: Quantity::ManaSpentToCast,
        }),
        except: CopyExceptions {
            add_subtypes: vec!["Bird".to_string()],
            add_abilities: vec![Ability::Keyword(Keyword::Flying)],
            ..Default::default()
        },
        then: None,
    }))
}
