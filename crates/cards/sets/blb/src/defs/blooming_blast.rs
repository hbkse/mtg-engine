use crate::ids::BLOOMING_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::TargetSpec;

// Blooming Blast: Gift a Treasure (You may promise an opponent a gift as you cast this spell. If you do, they create a Treasure token before its other effects. It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Blooming Blast deals 2 damage to target creature. If the gift was promised, Blooming Blast also deals 3 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLOOMING_BLAST, "Blooming Blast", "{1}{R}")
        .gift(Gift::Treasure)
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::damage(2, 0),
                Effect::when(
                    Condition::GiftPromised,
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                        amount: Amount::Fixed(3),
                    },
                ),
            ]),
        )
}
