use crate::ids::DEVASTATE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Devastate: Destroy target land. Devastate deals 1 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEVASTATE, "Devastate", "{3}{R}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature()),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: Amount::Fixed(1),
            },
        ]),
    )
}
