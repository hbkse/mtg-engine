use crate::helpers::*;
use crate::ids::OSTRICH_HORSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Ostrich-Horse: When this creature enters, mill three cards. You may put a land card from among them into your hand. If you don't, put a +1/+1 counter on this creature. (To mill three cards, put the top three cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OSTRICH_HORSE,
        "Ostrich-Horse",
        "{2}{G}",
        &["Bird", "Horse"],
        3,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            }.named("milled"),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .among(Objects::named("milled"))
                    .with_type(CardType::Land),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }.named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")).named("returned"),
            // "If you don't": no land card was put into your hand.
            Effect::when(
                Condition::AmountEquals {
                    amount: Amount::named("returned"),
                    n: 0,
                },
                plus_one_counter(Objects::This),
            ),
        ]))
        .with_text("When this creature enters, mill three cards. You may put a land card from among them into your hand. If you don't, put a +1/+1 counter on this creature."),
    )
}
