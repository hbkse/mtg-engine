use crate::helpers::*;
use crate::ids::KJELDORAN_OUTPOST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Kjeldoran Outpost: If this land would enter, sacrifice a Plains instead. If you do, put this land onto the battlefield. If you don't, put it into its owner's graveyard.
// {T}: Add {W}.
// {1}{W}, {T}: Create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::land(KJELDORAN_OUTPOST, "Kjeldoran Outpost")
        .with_ability(Ability::enters_only_if_you_sacrifice(
            ObjectFilter::permanent().subtype("Plains"),
            1,
        ))
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}"), Cost::Tap],
                vec![],
                Effect::create_tokens(token("10e", token_ids::SOLDIER_1_1_WHITE), 1),
            )
            .with_text("{1}{W}, {T}: Create a 1/1 white Soldier creature token."),
        )
}
