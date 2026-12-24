use crate::helpers::*;
use crate::ids::CHARMBREAKER_DEVILS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Charmbreaker Devils: At the beginning of your upkeep, return an instant or sorcery card at random from your graveyard to your hand.
// Whenever you cast an instant or sorcery spell, this creature gets +4/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHARMBREAKER_DEVILS, "Charmbreaker Devils", "{5}{R}", &["Devil"], 4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(instant_or_sorcery_in_your_graveyard()),
                        filter: instant_or_sorcery_in_your_graveyard(),
                        count: 1,
                    }.named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("At the beginning of your upkeep, return an instant or sorcery card at random from your graveyard to your hand."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, instant_or_sorcery_spell()),
                vec![],
                Effect::pump_self(4, 0),
            )
            .with_text("Whenever you cast an instant or sorcery spell, this creature gets +4/+0 until end of turn."),
        )
}
