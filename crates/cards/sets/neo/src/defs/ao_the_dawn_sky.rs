use crate::helpers::*;
use crate::ids::AO_THE_DAWN_SKY;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Vigilance},
    Trigger,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Together};

// Ao, the Dawn Sky: Flying, vigilance
// When Ao dies, choose one —
// • Look at the top seven cards of your library. Put any number of nonland permanent cards with total mana value 4 or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order.
// • Put two +1/+1 counters on each permanent you control that's a creature or Vehicle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AO_THE_DAWN_SKY,
        "Ao, the Dawn Sky",
        "{3}{W}{W}",
        &["Dragon", "Spirit"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Flying, Vigilance])
    .with_ability(
        Ability::triggered_modal(
            Trigger::dies(ObjectFilter::attached_self()),
            None,
            vec![
                (
                    vec![],
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(7),
                        filter: ObjectFilter::card_in_library().any_type(&[
                            CardType::Artifact,
                            CardType::Creature,
                            CardType::Enchantment,
                            CardType::Planeswalker,
                            CardType::Battle,
                        ]),
                        min: 0,
                        max: 7,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        together: vec![Together::TotalManaValueAtMost(
                            mtg_engine_core::effect::Amount::Fixed(4),
                        )],
                    },
                ),
                (
                    vec![],
                    Effect::PutCounters {
                        on: Objects::Matching(creature_or_vehicle().you_control()),
                        counter: CounterKind::PlusOnePlusOne,
                        count: mtg_engine_core::effect::Amount::Fixed(2),
                    },
                ),
            ],
            false,
        )
        .with_text("When Ao dies, choose one —\n• Look at the top seven cards of your library. Put any number of nonland permanent cards with total mana value 4 or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order.\n• Put two +1/+1 counters on each permanent you control that's a creature or Vehicle."),
    )
}
