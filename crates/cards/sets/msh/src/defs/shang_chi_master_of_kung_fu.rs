use crate::helpers::*;
use crate::ids::SHANG_CHI_MASTER_OF_KUNG_FU;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Shang-Chi, Master of Kung Fu: You may activate abilities of creatures you control as though those creatures had haste.
// {T}: Add two mana of any one color. Spend this mana only to activate abilities of creature sources.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHANG_CHI_MASTER_OF_KUNG_FU,
        "Shang-Chi, Master of Kung Fu",
        "{1}{G}",
        &["Human", "Warrior", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ActivateAsThoughHaste {
        filter: ObjectFilter::creature().you_control(),
    }))
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Choice {
            options: all_colors(),
            count: 2,
        },
        restriction: Some(ManaRestriction {
            equip_abilities: false,
            spells: None,
            abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any).with_type(Creature)),
            other_costs: false,
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
}
