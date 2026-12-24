use crate::helpers::*;
use crate::ids::KODAMA_OF_THE_CENTER_TREE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Kodama of the Center Tree: Kodama of the Center Tree's power and toughness are each equal to the number of Spirits you control.
// Kodama of the Center Tree has soulshift X, where X is the number of Spirits you control. (When this creature dies, you may return target Spirit card with mana value X or less from your graveyard to your hand.)
pub fn card() -> CardDefinition {
    let spirits = || count(ObjectFilter::permanent().subtype("Spirit").you_control());
    CardDefinition::creature(KODAMA_OF_THE_CENTER_TREE, "Kodama of the Center Tree", "{4}{G}", &["Spirit"], 0, 0)
    .legendary()
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
        power: spirits(),
        toughness: spirits(),
    }))
    .with_ability(Ability::soulshift_x(spirits()).with_text("Kodama of the Center Tree has soulshift X, where X is the number of Spirits you control. (When this creature dies, you may return target Spirit card with mana value X or less from your graveyard to your hand.)"))
}
