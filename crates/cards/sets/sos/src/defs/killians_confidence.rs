use crate::helpers::*;
use crate::ids::KILLIANS_CONFIDENCE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;

// Killian's Confidence: Target creature gets +1/+1 until end of turn. Draw a card.
// Whenever one or more creatures you control deal combat damage to a player, you may pay {W/B}. If you do, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KILLIANS_CONFIDENCE, "Killian's Confidence", "{W}{B}")
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::OneOrMore(
                    EventFilter::player_dealt_damage(Who::Any, Some(true)).source(creatures_you_control()),
                ),
                None,
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{W/B}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("Whenever one or more creatures you control deal combat damage to a player, you may pay {W/B}. If you do, return this card from your graveyard to your hand."),
        )
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![Effect::pump(0, 1, 1), Effect::draw(1)]),
        )
}
