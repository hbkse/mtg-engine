use crate::ids::FLESH_ALLERGY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flesh Allergy: As an additional cost to cast this spell, sacrifice a creature.
// Destroy target creature. Its controller loses life equal to the number of creatures that died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLESH_ALLERGY, "Flesh Allergy", "{2}{B}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature(),
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Its controller as it last existed (608.2h); counted after
                // the destruction, so the target and the sacrificed creature
                // are among them.
                Effect::LoseLife {
                    player: PlayerRef::ControllerOfTarget(0),
                    amount: Amount::count_this_turn(EventFilter::dies(ObjectFilter::creature())),
                },
            ]),
        )
}
