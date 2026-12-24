use crate::helpers::*;
use crate::ids::MOONSILVER_SPEAR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Moonsilver Spear: Equipped creature has first strike.
// Whenever equipped creature attacks, create a 4/4 white Angel creature token with flying.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MOONSILVER_SPEAR, "Moonsilver Spear", "{4}", "{4}")
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::FirstStrike))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::create_tokens(token("avr", token_ids::ANGEL_4_4_WHITE_FLYING), 1),
            )
            .with_text("Whenever equipped creature attacks, create a 4/4 white Angel creature token with flying."),
        )
}
