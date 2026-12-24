use crate::ids::CREEPING_BLOODSUCKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Creeping Bloodsucker: At the beginning of your upkeep, this creature deals 1 damage to each opponent. You gain life equal to the damage dealt this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CREEPING_BLOODSUCKER, "Creeping Bloodsucker", "{1}{B}", &["Vampire"], 1, 2)
        .with_ability(Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::Fixed(1),
                }.named("damaged"),
                // Rule 120.3: the damage actually dealt.
                Effect::GainLife { player: PlayerRef::Controller, amount: Amount::named("damaged") },
            ]),
        ).with_text("At the beginning of your upkeep, this creature deals 1 damage to each opponent. You gain life equal to the damage dealt this way."))
}
