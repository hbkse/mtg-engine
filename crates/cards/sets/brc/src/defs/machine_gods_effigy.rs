use crate::helpers::*;
use crate::ids::MACHINE_GODS_EFFIGY;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Machine God's Effigy: You may have this artifact enter as a copy of any creature on the battlefield, except it's an artifact and it has "{T}: Add {U}." (It's not a creature.)
// {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MACHINE_GODS_EFFIGY, "Machine God's Effigy", "{4}")
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::creature(),
            except: CopyExceptions {
                set_types: Some(vec![CardType::Artifact]),
                add_abilities: vec![Ability::tap_for_mana(ManaType::Blue)],
                ..Default::default()
            },
            then: None,
        }))
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
}
