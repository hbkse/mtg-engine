use crate::helpers::*;
use crate::ids::PYREWILD_SHAMAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Pyrewild Shaman: Bloodrush — {1}{R}, Discard this card: Target attacking creature gets +3/+1 until end of turn.
// Whenever one or more creatures you control deal combat damage to a player, if this card is in your graveyard, you may pay {3}. If you do, return this card to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PYREWILD_SHAMAN, "Pyrewild Shaman", "{2}{R}", &["Goblin", "Shaman"], 3, 1)
        .with_ability(bloodrush(
            "{1}{R}",
            Effect::pump(0, 3, 1),
            "Bloodrush — {1}{R}, Discard this card: Target attacking creature gets +3/+1 until end of turn.",
        ))
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(ObjectFilter::creature().you_control())
                        .with(EventPredicate::Combat(true))
                        .by(Who::Any),
                ),
                // Rule 603.4: checked again as it resolves.
                Some(Condition::this_card_in_your_graveyard()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{3}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("Whenever one or more creatures you control deal combat damage to a player, if this card is in your graveyard, you may pay {3}. If you do, return this card to your hand."),
        )
}
