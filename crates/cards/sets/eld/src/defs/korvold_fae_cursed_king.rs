use crate::ids::KORVOLD_FAE_CURSED_KING;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Korvold, Fae-Cursed King: Flying
// Whenever Korvold enters or attacks, sacrifice another permanent.
// Whenever you sacrifice a permanent, put a +1/+1 counter on Korvold and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KORVOLD_FAE_CURSED_KING,
        "Korvold, Fae-Cursed King",
        "{2}{B}{R}{G}",
        &["Dragon", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().you_control().other(),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever Korvold enters or attacks, sacrifice another permanent."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control()),
            vec![],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
                Effect::draw(1),
            ]),
        )
        .with_text(
            "Whenever you sacrifice a permanent, put a +1/+1 counter on Korvold and draw a card.",
        ),
    )
}
