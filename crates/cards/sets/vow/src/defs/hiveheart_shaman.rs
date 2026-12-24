use crate::helpers::*;
use crate::ids::HIVEHEART_SHAMAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, SharedQuality};

// Hiveheart Shaman: Whenever this creature attacks, you may search your library for a basic land card that doesn't share a land type with a land you control, put that card onto the battlefield, then shuffle.
// {5}{G}: Create a 1/1 green Insect creature token. Put X +1/+1 counters on it, where X is the number of basic land types among lands you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let lands_you_control = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::creature(
        HIVEHEART_SHAMAN,
        "Hiveheart Shaman",
        "{3}{G}",
        &["Human", "Shaman"],
        3,
        5,
    )
    // Rule 205.3i: a land type it doesn't share.
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::basic_land_card_in_library().with(Predicate::Not(
                        Box::new(Predicate::Shares {
                            quality: SharedQuality::LandType,
                            with: Box::new(lands_you_control()),
                            same_controller: false,
                            with_each: false,
                        }),
                    )),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Battlefield,
                }),
            },
        )
        .with_text("Whenever this creature attacks, you may search your library for a basic land card that doesn't share a land type with a land you control, put that card onto the battlefield, then shuffle."),
    )
    // Rule 305.6: basic land types among lands you control.
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{5}{G}")],
            vec![],
            Effect::create_tokens(token("vow", token_ids::INSECT_1_1_GREEN), 1)
                .entering_with_counters(
                    CounterKind::PlusOnePlusOne,
                    Amount::Aggregate {
                        over: Objects::Matching(lands_you_control()),
                        what: Aggregate::BasicLandTypes,
                    },
                ),
        )
        .with_text("{5}{G}: Create a 1/1 green Insect creature token. Put X +1/+1 counters on it, where X is the number of basic land types among lands you control. Activate only as a sorcery."),
    )
}
