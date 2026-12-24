use crate::helpers::*;
use crate::ids::LAUNCH_PARTY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Launch Party: As an additional cost to cast this spell, sacrifice a creature.
// Destroy target creature. Its controller loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LAUNCH_PARTY, "Launch Party", "{3}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature(),
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                lose(2, PlayerRef::ControllerOfTarget(0)),
            ]),
        )
}
