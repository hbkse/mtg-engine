use crate::ids::PLAGIARIZE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Plagiarize: Until end of turn, if target player would draw a card, instead that player skips that draw and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PLAGIARIZE, "Plagiarize", "{3}{U}").spell(
        vec![TargetSpec::player()],
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::TargetPlayer(0),
                condition: None,
                already_drawn: 0,
            },
            // Rule 614.10: skipping the draw is doing nothing instead.
            instead: Instead::Effect(Box::new(Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            })),
        })]),
    )
}
