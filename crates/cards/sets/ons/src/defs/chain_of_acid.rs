use crate::ids::CHAIN_OF_ACID;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chain of Acid: Destroy target noncreature permanent. Then that permanent's controller may copy this spell and may choose a new target for that copy.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHAIN_OF_ACID, "Chain of Acid", "{3}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().not_type(CardType::Creature),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::may_copy_this_spell(PlayerRef::ControllerOfTarget(0)),
        ]),
    )
}
