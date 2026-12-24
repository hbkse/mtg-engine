use crate::helpers::*;
use crate::ids::EXALTED_FLAMER_OF_TZEENTCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Exalted Flamer of Tzeentch: Sorcerous Inspiration — At the beginning of your upkeep, return an instant or sorcery card at random from your graveyard to your hand.
// Fire of Tzeentch — Whenever you cast an instant or sorcery spell, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EXALTED_FLAMER_OF_TZEENTCH, "Exalted Flamer of Tzeentch", "{2}{U}{R}", &["Demon"], 2, 4)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(instant_or_sorcery_in_your_graveyard()),
                        filter: instant_or_sorcery_in_your_graveyard(),
                        count: 1,
                    }
                    .named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("Sorcerous Inspiration — At the beginning of your upkeep, return an instant or sorcery card at random from your graveyard to your hand."),
        )
        .with_ability(
            Ability::triggered(Trigger::you_cast(instant_or_sorcery_spell()), vec![], each_opponent_damage(1)).with_text("Fire of Tzeentch — Whenever you cast an instant or sorcery spell, this creature deals 1 damage to each opponent."),
        )
}
