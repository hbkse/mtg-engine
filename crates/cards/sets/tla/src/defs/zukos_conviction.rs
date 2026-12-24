use crate::helpers::*;
use crate::ids::ZUKOS_CONVICTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Zuko's Conviction: Kicker {4} (You may pay an additional {4} as you cast this spell.)
// Return target creature card from your graveyard to your hand. If this spell was kicked, instead put that card onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ZUKOS_CONVICTION, "Zuko's Conviction", "{B}")
        .with_ability(Ability::kicker("{4}"))
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::if_else(
                Condition::Kicked,
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: true,
                    counters: vec![],
                },
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        )
}
