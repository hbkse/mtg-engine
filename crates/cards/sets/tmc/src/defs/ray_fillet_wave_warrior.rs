use crate::helpers::*;
use crate::ids::RAY_FILLET_WAVE_WARRIOR;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ray Fillet, Wave Warrior: Flying
// Evolve (Whenever a creature you control enters, if that creature has greater power or toughness than this creature, put a +1/+1 counter on this creature.)
// Whenever a creature you control with a counter on it deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAY_FILLET_WAVE_WARRIOR, "Ray Fillet, Wave Warrior", "{2}{U}", &["Fish", "Mutant"], 0, 2)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::evolve())
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    creatures_you_control().with_any_counter(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever a creature you control with a counter on it deals combat damage to a player, draw a card."),
        )
}
