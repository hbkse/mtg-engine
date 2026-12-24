use crate::helpers::*;
use crate::ids::KARVANISTA_LOYAL_LUPARI_LUPARI_SHIELD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Karvanista, Loyal Lupari: Vigilance, trample, haste
// Whenever Karvanista attacks, put a +1/+1 counter on each Human you control.
// // Lupari Shield: Humans you control gain indestructible until your next turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARVANISTA_LOYAL_LUPARI_LUPARI_SHIELD,
        "Karvanista, Loyal Lupari",
        "{4}{G}",
        &["Alien", "Dog", "Soldier"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            put_counters(
                Objects::Matching(ObjectFilter::permanent().subtype("Human").you_control()),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        )
        .with_text("Whenever Karvanista attacks, put a +1/+1 counter on each Human you control."),
    )
    .with_adventure(
        CardDefinition::sorcery(
            KARVANISTA_LOYAL_LUPARI_LUPARI_SHIELD,
            "Lupari Shield",
            "{1}{G}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(
                Objects::Matching(ObjectFilter::permanent().subtype("Human").you_control()),
                Keyword::Indestructible,
            ))),
        ),
    )
}
