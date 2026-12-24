use crate::helpers::*;
use crate::ids::CASTLE_ARDENVALE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::White;
use mtg_engine_core::target::ObjectFilter;

// Castle Ardenvale: This land enters tapped unless you control a Plains.
// {T}: Add {W}.
// {2}{W}{W}, {T}: Create a 1/1 white Human creature token.
pub fn card() -> CardDefinition {
    CardDefinition::land(CASTLE_ARDENVALE, "Castle Ardenvale")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Plains"),
        )))
        .with_ability(Ability::tap_for_mana(White))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}{W}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("eld", token_ids::HUMAN_1_1_WHITE), 1),
            )
            .with_text("{2}{W}{W}, {T}: Create a 1/1 white Human creature token."),
        )
}
