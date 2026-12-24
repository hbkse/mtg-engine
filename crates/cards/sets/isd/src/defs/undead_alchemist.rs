use crate::helpers::*;
use crate::ids::UNDEAD_ALCHEMIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Undead Alchemist: If a Zombie you control would deal combat damage to a player, instead that player mills that many cards.
// Whenever a creature card is put into an opponent's graveyard from their library, exile that card and create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDEAD_ALCHEMIST,
        "Undead Alchemist",
        "{3}{U}",
        &["Zombie"],
        4,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: creatures_you_control().subtype("Zombie"),
            opponents_only: false,
            combat: Some(true),
            to: None,
            to_player: Some(Who::Any),
        },
        instead: Instead::Effect(Box::new(Effect::Mill {
            player: PlayerRef::Triggering,
            count: Amount::EventAmount,
        })),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Library)
                    .to(FilterZone::Graveyard)
                    .object(
                        ObjectFilter::in_zone(FilterZone::Graveyard)
                            .with_type(CardType::Creature)
                            .owned_by(ControllerFilter::Opponent),
                    ),
            ),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Triggering),
                Effect::create_tokens(token("isd", token_ids::ZOMBIE_2_2_BLACK), 1),
            ]),
        )
        .with_text("Whenever a creature card is put into an opponent's graveyard from their library, exile that card and create a 2/2 black Zombie creature token."),
    )
}
