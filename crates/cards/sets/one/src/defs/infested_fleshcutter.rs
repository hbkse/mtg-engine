use crate::helpers::*;
use crate::ids::INFESTED_FLESHCUTTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Infested Fleshcutter: Equipped creature gets +2/+0.
// Whenever equipped creature attacks, create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and "This token can't block." (Players dealt combat damage by it also get a poison counter.)
// Equip {2}{W}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(INFESTED_FLESHCUTTER, "Infested Fleshcutter", "{1}{W}", "{2}{W}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::create_tokens(token("one", token_ids::PHYREXIAN_MITE), 1),
            )
            .with_text("Whenever equipped creature attacks, create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and \"This token can't block.\""),
        )
}
