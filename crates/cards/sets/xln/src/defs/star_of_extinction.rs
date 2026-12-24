use crate::helpers::*;
use crate::ids::STAR_OF_EXTINCTION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Star of Extinction: Destroy target land. Star of Extinction deals 20 damage to each creature and each planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STAR_OF_EXTINCTION, "Star of Extinction", "{5}{R}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(creature_or_planeswalker()),
                amount: Amount::Fixed(20),
            },
        ]),
    )
}
