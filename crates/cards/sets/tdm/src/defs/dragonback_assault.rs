use crate::helpers::*;
use crate::ids::DRAGONBACK_ASSAULT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};

// Dragonback Assault: When this enchantment enters, it deals 3 damage to each creature and each planeswalker.
// Landfall — Whenever a land you control enters, create a 4/4 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DRAGONBACK_ASSAULT, "Dragonback Assault", "{3}{G}{U}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(creature_or_planeswalker()),
                    amount: Amount::Fixed(3),
                },
            )
            .with_text("When this enchantment enters, it deals 3 damage to each creature and each planeswalker."),
        )
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::create_tokens(token("tdm", token_ids::DRAGON_4_4_RED_FLYING), 1),
            )
            .with_text("Landfall — Whenever a land you control enters, create a 4/4 red Dragon creature token with flying."),
        )
}
