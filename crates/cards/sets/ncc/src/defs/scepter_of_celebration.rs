use crate::helpers::*;
use crate::ids::SCEPTER_OF_CELEBRATION;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scepter of Celebration: Equipped creature gets +2/+0 and has trample.
// Whenever equipped creature deals combat damage to a player, create that many 1/1 green and white Citizen creature tokens.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCEPTER_OF_CELEBRATION, "Scepter of Celebration", "{2}{G}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN),
                    Amount::EventAmount,
                ),
            )
            .with_text("Whenever equipped creature deals combat damage to a player, create that many 1/1 green and white Citizen creature tokens."),
        )
        .with_ability(Ability::equip("{3}"))
}
