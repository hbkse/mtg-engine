use crate::ids::MIJAE_DJINN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Mijae Djinn: Whenever this creature attacks, flip a coin. If you lose the flip, remove this creature from combat and tap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIJAE_DJINN, "Mijae Djinn", "{R}{R}{R}", &["Djinn"], 6, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                // Rules 705.2, 506.4.
                Effect::flip_coin(
                    None,
                    Some(Effect::seq(vec![
                        Effect::RemoveFromCombat(Objects::This),
                        Effect::Tap(Objects::This),
                    ])),
                ),
            )
            .with_text("Whenever this creature attacks, flip a coin. If you lose the flip, remove this creature from combat and tap it."),
        )
}
