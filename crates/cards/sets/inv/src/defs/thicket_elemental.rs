use crate::ids::THICKET_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Thicket Elemental: Kicker {1}{G}
// When this creature enters, if it was kicked, you may reveal cards from the top of your library until you reveal a creature card. If you do, put that card onto the battlefield and shuffle all other cards revealed this way into your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THICKET_ELEMENTAL, "Thicket Elemental", "{3}{G}{G}", &["Elemental"], 4, 4).with_ability(Ability::kicker("{1}{G}"))
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::ShuffleLibrary,
                    count: None,
                    choose: None,
                }),
            },
        )
        .with_text("When this creature enters, if it was kicked, you may reveal cards from the top of your library until you reveal a creature card. If you do, put that card onto the battlefield and shuffle all other cards revealed this way into your library."),
    )
}
