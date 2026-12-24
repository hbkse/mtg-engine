use crate::helpers::*;
use crate::ids::POLLENBRIGHT_WINGS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pollenbright Wings: Enchant creature
// Enchanted creature has flying.
// Whenever enchanted creature deals combat damage to a player, create that many 1/1 green Saproling creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::aura(POLLENBRIGHT_WINGS, "Pollenbright Wings", "{4}{G}{W}", ObjectFilter::creature())
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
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
                    token("rav", token_ids::SAPROLING),
                    Amount::EventAmount,
                ),
            )
            .with_text("Whenever enchanted creature deals combat damage to a player, create that many 1/1 green Saproling creature tokens."),
        )
}
