use crate::ids::COPY_ARTIFACT;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Copy Artifact: You may have this enchantment enter as a copy of any artifact on the battlefield, except it's an enchantment in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COPY_ARTIFACT, "Copy Artifact", "{1}{U}").with_ability(
        // Rules 707.9b, 614.1c.
        Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::permanent().with_type(CardType::Artifact),
            except: CopyExceptions {
                add_types: vec![CardType::Enchantment],
                ..CopyExceptions::default()
            },
            then: None,
        }),
    )
}
