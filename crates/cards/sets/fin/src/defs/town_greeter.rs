use crate::ids::TOWN_GREETER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Town Greeter: When this creature enters, mill four cards. You may put a land card from among them into your hand. If you put a Town card into your hand this way, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOWN_GREETER,
        "Town Greeter",
        "{1}{G}",
        &["Human", "Citizen"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            }.named("milled"),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .with_type(CardType::Land)
                    .among(Objects::named("milled")),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }.named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")).named("returned"),
            // Rule 608.2c: only if a Town card went to your hand.
            Effect::when(
                mtg_engine_core::effect::Condition::Matches {
                    what: Objects::named("returned"),
                    filter: ObjectFilter::card_in_hand().subtype("Town"),
                },
                Effect::gain_life(2),
            ),
        ]))
        .with_text("When this creature enters, mill four cards. You may put a land card from among them into your hand. If you put a Town card into your hand this way, you gain 2 life."),
    )
}
