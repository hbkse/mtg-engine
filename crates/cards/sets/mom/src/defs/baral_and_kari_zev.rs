use crate::helpers::*;
use crate::ids::BARAL_AND_KARI_ZEV;
use crate::token_ids;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{FirstStrike, Haste, Menace},
    Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, SharedQuality};

// Baral and Kari Zev: First strike, menace
// Whenever you cast your first instant or sorcery spell each turn, you may cast a spell with lesser mana value that shares a card type with it from your hand without paying its mana cost. If you don't, create First Mate Ragavan, a legendary 2/1 red Monkey Pirate creature token. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARAL_AND_KARI_ZEV,
        "Baral and Kari Zev",
        "{1}{U}{R}",
        &["Human"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[FirstStrike, Menace])
    .with_ability(
        // Lesser than its mana value, sharing a card type with it.
        Ability::triggered(
            Trigger::casts_nth(Who::You, instant_or_sorcery_spell(), 1),
            vec![],
            Effect::seq(vec![
                Effect::CastIfAble {
less: 0,
                    what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    // "A spell with lesser mana value that shares a card
                    // type with it": the spell as cast (601.3, 716.3), not
                    // the card.
                    spell_max_mana_value: None,
                    spells: Some(
                        ObjectFilter::spell()
                            .shares(
                                SharedQuality::CardType,
                                ObjectFilter::in_zone(FilterZone::Any).with(Predicate::Is(Objects::Triggering)),
                            )
                            .max_mana_value_amount(Amount::Plus(
                                Box::new(Amount::Quantity {
                                    of: Objects::Triggering,
                                    what: Quantity::ManaValue,
                                }),
                                -1,
                            )),
                    ),
                }.named("cast"),
                // "If you don't": nothing was cast.
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("cast"),
                        n: 0,
                    },
                    Effect::seq(vec![
                        Effect::create_tokens(token("mom", token_ids::FIRST_MATE_RAGAVAN), 1).named("created"),
                        Effect::gain_keyword(Objects::named("created"), Haste),
                    ]),
                ),
            ]),
        )
        .with_text("Whenever you cast your first instant or sorcery spell each turn, you may cast a spell with lesser mana value that shares a card type with it from your hand without paying its mana cost. If you don't, create First Mate Ragavan, a legendary 2/1 red Monkey Pirate creature token. It gains haste until end of turn."),
    )
}
