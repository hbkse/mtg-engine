use crate::ids::MELT_TERRAIN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Melt Terrain: Destroy target land. Melt Terrain deals 2 damage to that land's controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MELT_TERRAIN, "Melt Terrain", "{2}{R}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            // Rule 608.2h: its controller as it last existed.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                amount: Amount::Fixed(2),
            },
        ]),
    )
}
