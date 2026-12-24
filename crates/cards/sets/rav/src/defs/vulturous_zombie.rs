use crate::ids::VULTUROUS_ZOMBIE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vulturous Zombie: Flying
// Whenever a card is put into an opponent's graveyard from anywhere, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VULTUROUS_ZOMBIE, "Vulturous Zombie", "{3}{B}{G}", &["Plant", "Zombie"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::card_in_graveyard()
                        .owned_by(ControllerFilter::Opponent)
                        .token(false),
                    FilterZone::Any,
                ),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Whenever a card is put into an opponent's graveyard from anywhere, put a +1/+1 counter on this creature."),
        )
}
