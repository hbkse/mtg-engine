use crate::helpers::*;
use crate::ids::DEEPROOT_WATERS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deeproot Waters: Whenever you cast a Merfolk spell, create a 1/1 blue Merfolk creature token with hexproof. (A creature with hexproof can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEEPROOT_WATERS, "Deeproot Waters", "{2}{U}").with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Merfolk")),
            vec![],
            Effect::create_tokens(token("xln", token_ids::MERFOLK_1_1_BLUE_HEXPROOF), 1),
        )
        .with_text("Whenever you cast a Merfolk spell, create a 1/1 blue Merfolk creature token with hexproof."),
    )
}
