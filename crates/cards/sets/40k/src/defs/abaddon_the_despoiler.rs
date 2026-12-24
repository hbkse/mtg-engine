use crate::ids::ABADDON_THE_DESPOILER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Abaddon the Despoiler: Trample
// Mark of Chaos Ascendant — During your turn, spells you cast from your hand with mana value X or less have cascade, where X is the total amount of life your opponents have lost this turn.
// Rule 610.5: judged as the spell is cast, its X included (202.3e).
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABADDON_THE_DESPOILER,
        "Abaddon the Despoiler",
        "{2}{U}{B}{R}",
        &["Astartes", "Warrior"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell()
                .cast_from_hand()
                .max_mana_value_amount(Amount::SumEvents {
                    event: EventFilter::life_lost(Who::Opponent),
                    window: Window::ThisTurn,
                }),
            ability: Box::new(Ability::cascade()),
        },
    ))
}
