use crate::helpers::*;
use crate::ids::INSCRIPTION_OF_RUIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Inscription of Ruin: Kicker {2}{B}{B}
// Choose one. If this spell was kicked, choose any number instead.
// • Target opponent discards two cards.
// • Return target creature card with mana value 2 or less from your graveyard to the battlefield.
// • Destroy target creature with mana value 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INSCRIPTION_OF_RUIN, "Inscription of Ruin", "{2}{B}")
        .with_ability(Ability::kicker("{2}{B}{B}"))
        .modal(vec![
            (
                vec![TargetSpec::opponent()],
                discard_for(2, PlayerRef::Target(0)),
            ),
            (
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard().max_mana_value(2),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::creature().max_mana_value(3),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
        ])
        .choosing_more_if(Condition::Kicked, 1, 3)
}
