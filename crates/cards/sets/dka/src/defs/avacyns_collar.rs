use crate::helpers::*;
use crate::ids::AVACYNS_COLLAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Avacyn's Collar: Equipped creature gets +1/+0 and has vigilance.
// Whenever equipped creature dies, if it was a Human, create a 1/1 white Spirit creature token with flying.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(AVACYNS_COLLAR, "Avacyn's Collar", "{1}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached().subtype("Human")),
                vec![],
                Effect::create_tokens(token("dka", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
            )
            .with_text("Whenever equipped creature dies, if it was a Human, create a 1/1 white Spirit creature token with flying."),
        )
}
