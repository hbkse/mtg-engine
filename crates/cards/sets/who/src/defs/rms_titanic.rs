use crate::helpers::token;
use crate::ids::RMS_TITANIC;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// RMS Titanic: Flying, trample
// When RMS Titanic deals combat damage to a player, sacrifice it and create that many Treasure tokens.
// Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RMS_TITANIC, "RMS Titanic", "{3}{R}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(7, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("who", token_ids::TREASURE),
                        Amount::EventAmount,
                    ),
                ]),
            )
            .with_text("When RMS Titanic deals combat damage to a player, sacrifice it and create that many Treasure tokens."),
        )
        .with_ability(Ability::crew(3))
}
