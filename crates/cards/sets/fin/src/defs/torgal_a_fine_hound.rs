use crate::helpers::*;
use crate::ids::TORGAL_A_FINE_HOUND;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Torgal, A Fine Hound: Whenever you cast your first Human creature spell each turn, that creature enters with an additional +1/+1 counter on it for each Dog and/or Wolf you control.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        TORGAL_A_FINE_HOUND,
        "Torgal, A Fine Hound",
        "{1}{G}",
        &["Wolf"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(
                Who::You,
                ObjectFilter::spell()
                    .with_type(CardType::Creature)
                    .subtype("Human"),
                1,
            ),
            vec![],
            // The spell gets the replacement effect (rules 614.1c, 400.7a);
            // the Dogs and Wolves are counted as this resolves (608.2h).
            Effect::gain_ability(
                Objects::Triggering,
                Ability::Static(StaticAbility::EntersWithCounters {
                    filter: ObjectFilter::attached_self(),
                    counter: CounterKind::PlusOnePlusOne,
                    count: count(
                        ObjectFilter::permanent()
                            .you_control()
                            .any_of(vec![any().subtype("Dog"), any().subtype("Wolf")]),
                    ),
                    condition: None,
                }),
            ),
        )
        .with_text("Whenever you cast your first Human creature spell each turn, that creature enters with an additional +1/+1 counter on it for each Dog and/or Wolf you control."),
    )
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
