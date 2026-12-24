use crate::ids::DACKS_DUPLICATE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Dack's Duplicate: You may have this creature enter as a copy of any creature on the battlefield, except it has haste and dethrone. (Whenever it attacks the player with the most life or tied for most life, put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DACKS_DUPLICATE,
        "Dack's Duplicate",
        "{2}{U}{R}",
        &["Shapeshifter"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            add_abilities: vec![Ability::Keyword(Keyword::Haste), Ability::dethrone()],
            ..Default::default()
        },
        then: None,
    }))
}
