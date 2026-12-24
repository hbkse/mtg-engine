use crate::helpers::*;
use crate::ids::HORN_OF_VALHALLA_YSGARDS_CALL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Horn of Valhalla: Equipped creature gets +1/+1 for each creature you control.
// Equip {3}
// // Ysgard's Call: Create X 1/1 white Soldier creature tokens. (Then exile this card. You may cast the artifact later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        HORN_OF_VALHALLA_YSGARDS_CALL,
        "Horn of Valhalla",
        "{1}{W}",
        "{3}",
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: count(creatures_you_control()),
        toughness: count(creatures_you_control()),
    }))
    .with_adventure(
        CardDefinition::sorcery(HORN_OF_VALHALLA_YSGARDS_CALL, "Ysgard's Call", "{X}{W}{W}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("clb", token_ids::SOLDIER_1_1_WHITE),
                    Amount::X,
                ),
            ),
    )
}
