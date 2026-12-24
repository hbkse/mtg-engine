use crate::ids::WHISPERING_SNITCH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;

// Whispering Snitch: Whenever you surveil for the first time each turn, this creature deals 1 damage to each opponent and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHISPERING_SNITCH,
        "Whispering Snitch",
        "{1}{B}",
        &["Vampire", "Rogue"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::surveilled(Who::You).nth(1)),
            vec![],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::Fixed(1),
                },
                Effect::gain_life(1),
            ]),
        )
        .with_text("Whenever you surveil for the first time each turn, this creature deals 1 damage to each opponent and you gain 1 life."),
    )
}
