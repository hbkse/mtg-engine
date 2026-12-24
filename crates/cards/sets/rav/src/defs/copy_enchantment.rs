use crate::ids::COPY_ENCHANTMENT;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Copy Enchantment: You may have this enchantment enter as a copy of any enchantment on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COPY_ENCHANTMENT, "Copy Enchantment", "{2}{U}").with_ability(
        Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::permanent().with_type(CardType::Enchantment),
            except: CopyExceptions::default(),
            then: None,
        }),
    )
}
