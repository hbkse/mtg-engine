use crate::ids::COPY_LAND;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Copy Land: You may have this enchantment enter as a copy of any land on the battlefield, except it's an enchantment in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COPY_LAND, "Copy Land", "{2}{U}").with_ability(
        // Rules 707.9b, 614.1c.
        Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::permanent().with_type(CardType::Land),
            except: CopyExceptions {
                add_types: vec![CardType::Enchantment],
                ..CopyExceptions::default()
            },
            then: None,
        }),
    )
}
