use crate::helpers::*;
use crate::ids::BETRAYAL_OF_FLESH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Betrayal of Flesh: Choose one —
// • Destroy target creature.
// • Return target creature card from your graveyard to the battlefield.
// Entwine—Sacrifice three lands.
pub fn card() -> CardDefinition {
    let land = || Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Land));
    CardDefinition::instant(BETRAYAL_OF_FLESH, "Betrayal of Flesh", "{5}{B}")
        .modal(vec![
            (
                vec![TargetSpec::creature()],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::put_onto_battlefield(Objects::Target(0)),
            ),
        ])
        .with_ability(Ability::entwine_with(vec![land(), land(), land()]))
}
