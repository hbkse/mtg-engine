use crate::helpers::*;
use crate::ids::PARCELBEAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Parcelbeast: Mutate {G}{U} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// {1}, {T}: Look at the top card of your library. If it's a land card, you may put it onto the battlefield. If you don't put the card onto the battlefield, put it into your hand.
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
    CardDefinition::creature(
        PARCELBEAST,
        "Parcelbeast",
        "{2}{G}{U}",
        &["Elemental", "Beast"],
        2,
        4,
    )
    .mutate("{G}{U}")
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                look(
                    ObjectFilter::card_in_library().with_type(CardType::Land),
                    0,
                    CardDestination::Battlefield,
                )
                .named("taken"),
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
        .with_text("{1}, {T}: Look at the top card of your library. If it's a land card, you may put it onto the battlefield. If you don't put the card onto the battlefield, put it into your hand."),
    )
}
