use crate::helpers::*;
use crate::ids::CAMPUS_RENOVATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayUntil};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Campus Renovation: Return up to one target artifact or enchantment card from your graveyard to the battlefield. Exile the top two cards of your library. Until the end of your next turn, you may play those cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CAMPUS_RENOVATION, "Campus Renovation", "{3}{R}{W}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Artifact, CardType::Enchantment]),
            )
            .optional(),
        ],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            may_play_top(2, None, PlayUntil::EndOfYourNextTurn),
        ]),
    )
}
