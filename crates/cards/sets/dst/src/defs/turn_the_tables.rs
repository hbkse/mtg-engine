use crate::ids::TURN_THE_TABLES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageShield;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Turn the Tables: All combat damage that would be dealt to you this turn is dealt to target attacking creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TURN_THE_TABLES, "Turn the Tables", "{3}{W}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        DamageShield::to(DamageTo::Players(PlayerRef::Controller))
            .combat()
            .redirect_to(DamageTo::Target(0))
            .effect(),
    )
}
