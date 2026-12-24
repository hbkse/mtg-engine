use crate::helpers::*;
use crate::ids::TOO_EVIL_TO_STAY_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Too Evil to Stay Dead: Teamwork 4 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 4 or more.)
// Choose target creature card in your graveyard with mana value 4 or less. If this spell was cast using teamwork, instead choose target creature card in your graveyard. Return the chosen card to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOO_EVIL_TO_STAY_DEAD, "Too Evil to Stay Dead", "{2}{B}")
        .with_ability(Ability::teamwork(4))
        .spell(
            // Rule 702.194c: the teamwork text replaces the target.
            vec![
                TargetSpec::object(creature_card_in_your_graveyard().max_mana_value(4))
                    .unless_teamwork(),
                TargetSpec::object(creature_card_in_your_graveyard()).if_teamwork(),
            ],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
}
