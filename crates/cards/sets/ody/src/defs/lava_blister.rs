use crate::helpers::*;
use crate::ids::LAVA_BLISTER;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lava Blister: Destroy target nonbasic land unless its controller has Lava Blister deal 6 damage to them.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAVA_BLISTER, "Lava Blister", "{1}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .not_supertype(Supertype::Basic),
        )],
        unless_damaged(
            PlayerRef::ControllerOfTarget(0),
            6,
            Effect::Destroy(Objects::Target(0)),
        ),
    )
}
