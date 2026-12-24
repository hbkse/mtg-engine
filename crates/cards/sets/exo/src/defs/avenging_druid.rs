use crate::helpers::*;
use crate::ids::AVENGING_DRUID;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Avenging Druid: Whenever this creature deals damage to an opponent, you may reveal cards from the top of your library until you reveal a land card. If you do, put that card onto the battlefield and put all other cards revealed this way into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVENGING_DRUID,
        "Avenging Druid",
        "{2}{G}",
        &["Human", "Druid"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Graveyard,
                    count: None,
                    choose: None,
                }),
            },
        )
        .with_text("Whenever this creature deals damage to an opponent, you may reveal cards from the top of your library until you reveal a land card. If you do, put that card onto the battlefield and put all other cards revealed this way into your graveyard."),
    )
}
