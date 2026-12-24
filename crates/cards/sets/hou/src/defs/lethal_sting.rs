use crate::ids::LETHAL_STING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lethal Sting: As an additional cost to cast this spell, put a -1/-1 counter on a creature you control.
// Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LETHAL_STING, "Lethal Sting", "{2}{B}")
        .with_ability(Ability::AdditionalCost(Cost::Blight(1)))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
}
