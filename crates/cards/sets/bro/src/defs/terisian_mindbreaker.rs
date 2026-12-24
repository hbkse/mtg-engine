use crate::helpers::*;
use crate::ids::TERISIAN_MINDBREAKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Terisian Mindbreaker: Whenever this creature attacks, defending player mills half their library, rounded up.
// Unearth {1}{U}{U}{U} ({1}{U}{U}{U}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERISIAN_MINDBREAKER,
        "Terisian Mindbreaker",
        "{7}",
        &["Juggernaut"],
        6,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // Rule 508.5: the player it attacks.
            Effect::Mill {
                player: PlayerRef::DefendingPlayer,
                count: Amount::Half {
                    of: Box::new(count(
                        ObjectFilter::in_zone(FilterZone::Library)
                            .owned_by(ControllerFilter::DefendingPlayer),
                    )),
                    round_up: true,
                },
            },
        )
        .with_text("Whenever this creature attacks, defending player mills half their library, rounded up."),
    )
    .with_ability(Ability::unearth("{1}{U}{U}{U}"))
}
