use crate::ids::FLESH_DUPLICATE;
use mtg_engine_core::ability::{
    Ability, CopyCountersIf, CopyExceptions, KeywordAbility, StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Flesh Duplicate: You may have this creature enter as a copy of any creature on the battlefield, except it has vanishing 3 if that creature doesn't have vanishing. (A permanent with vanishing 3 enters with three time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLESH_DUPLICATE,
        "Flesh Duplicate",
        "{U}{U}",
        &["Shapeshifter", "Rebel"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        // Rule 707.9a: the vanishing is part of the copy's copiable values.
        except: CopyExceptions::default().except_if(
            CopyCountersIf::Copied(
                ObjectFilter::creature().with_keyword_ability(KeywordAbility::Vanishing, false),
            ),
            CopyExceptions {
                add_abilities: Ability::vanishing(Some(3)),
                ..Default::default()
            },
        ),
        then: None,
    }))
}
