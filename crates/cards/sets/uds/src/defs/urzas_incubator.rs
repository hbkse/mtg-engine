use crate::ids::URZAS_INCUBATOR;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Urza's Incubator: As this artifact enters, choose a creature type.
// Creature spells of the chosen type cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(URZAS_INCUBATOR, "Urza's Incubator", "{3}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        // Rules 601.2f / 118.7a / 613.10: every player's spells.
        .with_ability(Ability::Static(StaticAbility::ForPlayers {
            players: ControllerFilter::Any,
            ability: Box::new(StaticAbility::CostReduction {
                spells: ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .chosen_type(),
                amount: 2,
                per: None,
            }),
        }))
}
