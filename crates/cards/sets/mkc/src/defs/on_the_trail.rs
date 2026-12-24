use crate::ids::ON_THE_TRAIL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// On the Trail: Whenever you draw your second card each turn, you may put a land card from your hand onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ON_THE_TRAIL, "On the Trail", "{1}{G}").with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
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
        .with_text("Whenever you draw your second card each turn, you may put a land card from your hand onto the battlefield tapped."),
    )
}
