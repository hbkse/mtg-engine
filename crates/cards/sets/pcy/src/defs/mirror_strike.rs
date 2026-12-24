use crate::ids::MIRROR_STRIKE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mirror Strike: All combat damage that would be dealt to you this turn by target unblocked creature is dealt to its controller instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIRROR_STRIKE, "Mirror Strike", "{3}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().attacking().unblocked(),
        )],
        // Rule 614.9.
        DamageShield::to(DamageTo::Players(PlayerRef::Controller))
            .combat()
            .from(Objects::Target(0))
            .redirect_to(DamageTo::Players(PlayerRef::ControllerOfTarget(0)))
            .effect(),
    )
}
