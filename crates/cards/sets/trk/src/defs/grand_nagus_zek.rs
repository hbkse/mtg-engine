use crate::helpers::*;
use crate::ids::GRAND_NAGUS_ZEK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Grand Nagus Zek: Grand Nagus Zek gets +1/+1 for each Treasure you control.
// Whenever another creature dies, create a Treasure token. This ability triggers only once each turn. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    let treasures = || count(ObjectFilter::permanent().subtype("Treasure").you_control());
    CardDefinition::creature(
        GRAND_NAGUS_ZEK,
        "Grand Nagus Zek",
        "{2}{B}",
        &["Ferengi", "Noble"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: treasures(),
        toughness: treasures(),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            Effect::create_tokens(token("trk", token_ids::TREASURE), 1),
        )
        .triggers_only_once_each_turn()
        .with_text("Whenever another creature dies, create a Treasure token. This ability triggers only once each turn. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
    )
}
