use crate::helpers::*;
use crate::ids::MYOJIN_OF_GRIM_BETRAYAL;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Myojin of Grim Betrayal: Myojin of Grim Betrayal enters with an indestructible counter on it if you cast it from your hand.
// Remove an indestructible counter from Myojin of Grim Betrayal: Put onto the battlefield under your control all creature cards in all graveyards that were put there from anywhere this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYOJIN_OF_GRIM_BETRAYAL,
        "Myojin of Grim Betrayal",
        "{5}{B}{B}{B}",
        &["Spirit"],
        5,
        2,
    )
    .legendary()
    // Rule 614.1c; an indestructible counter gives the keyword (122.1b).
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("indestructible"),
        count: Amount::Fixed(1),
        condition: Some(Condition::CastFromHand),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: named("indestructible"),
                count: 1,
            }],
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .entered_zone_this_turn(),
            )),
        )
        .with_text("Remove an indestructible counter from Myojin of Grim Betrayal: Put onto the battlefield under your control all creature cards in all graveyards that were put there from anywhere this turn."),
    )
}
