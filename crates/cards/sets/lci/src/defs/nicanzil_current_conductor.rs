use crate::ids::NICANZIL_CURRENT_CONDUCTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Nicanzil, Current Conductor: Whenever a creature you control explores a land card, you may put a land card from your hand onto the battlefield tapped.
// Whenever a creature you control explores a nonland card, put a +1/+1 counter on Nicanzil.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NICANZIL_CURRENT_CONDUCTOR,
        "Nicanzil, Current Conductor",
        "{G}{U}",
        &["Merfolk", "Scout"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::explores_card(ObjectFilter::creature().you_control(), true),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("Whenever a creature you control explores a land card, you may put a land card from your hand onto the battlefield tapped."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::explores_card(ObjectFilter::creature().you_control(), false),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a creature you control explores a nonland card, put a +1/+1 counter on Nicanzil."),
    )
}
