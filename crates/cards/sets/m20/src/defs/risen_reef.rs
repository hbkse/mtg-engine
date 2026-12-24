use crate::ids::RISEN_REEF;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Risen Reef: Whenever this creature or another Elemental you control enters, look at the top card of your library. If it's a land card, you may put it onto the battlefield tapped. If you don't put the card onto the battlefield, put it into your hand.
pub fn card() -> CardDefinition {
    let look = |filter: ObjectFilter, min: u32, destination: CardDestination| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibrary(1),
        filter,
        min,
        max: 1,
        destination,
        rest: RestDestination::Stay,
        together: vec![],
    };
    CardDefinition::creature(RISEN_REEF, "Risen Reef", "{1}{G}{U}", &["Elemental"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    Trigger::enters(
                        ObjectFilter::permanent()
                            .subtype("Elemental")
                            .you_control()
                            .other(),
                    ),
                ]),
                vec![],
                Effect::seq(vec![
                    look(
                        ObjectFilter::card_in_library().with_type(CardType::Land),
                        0,
                        CardDestination::BattlefieldTapped,
                    ).named("taken"),
                    // Only the same card: nothing moved, so it's still on top.
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::named("taken"),
                            n: 0,
                        },
                        look(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
                    ),
                ]),
            )
            .with_text("Whenever this creature or another Elemental you control enters, look at the top card of your library. If it's a land card, you may put it onto the battlefield tapped. If you don't put the card onto the battlefield, put it into your hand."),
        )
}
