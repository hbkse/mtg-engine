use crate::helpers::*;
use crate::ids::ROILING_TERRAIN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Roiling Terrain: Destroy target land, then Roiling Terrain deals damage to that land's controller equal to the number of land cards in that player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ROILING_TERRAIN, "Roiling Terrain", "{2}{R}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOfTarget(0),
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ThatPlayer),
                    amount: count(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Land)
                            .owned_by(ControllerFilter::ThatPlayer),
                    ),
                }),
            },
        ]),
    )
}
