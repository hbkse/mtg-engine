use crate::helpers::*;
use crate::ids::BRAIN_IN_A_JAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Brain in a Jar: {1}, {T}: Put a charge counter on this artifact, then you may cast an instant or sorcery spell with mana value equal to the number of charge counters on this artifact from your hand without paying its mana cost.
// {3}, {T}, Remove X charge counters from this artifact: Scry X.
pub fn card() -> CardDefinition {
    let charge = || CounterKind::Named("charge".into());
    CardDefinition::artifact(BRAIN_IN_A_JAR, "Brain in a Jar", "{2}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: charge(),
                        count: Amount::Fixed(1),
                    },
                    // Rules 608.2g / 118.8c: cast from the hand while this
                    // resolves, a spell whose mana value equals the counters.
                    Effect::CastAnyNumber {
                        what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                        free: true,
                        max: Some(1),
                        play_lands: false,
                        spells: Some(instant_or_sorcery_spell().mana_value_amount(
                            Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(charge()),
                            },
                        )),
                        max_total_mana_value: None,
                        exiled_instead_of_graveyard: false,
                    },
                ]),
            )
            .with_text("{1}, {T}: Put a charge counter on this artifact, then you may cast an instant or sorcery spell with mana value equal to the number of charge counters on this artifact from your hand without paying its mana cost."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{3}"),
                    Cost::Tap,
                    Cost::remove_counters_from(ObjectFilter::attached_self(), charge(), Amount::X),
                ],
                vec![],
                Effect::scry(Amount::X),
            )
            .with_text("{3}, {T}, Remove X charge counters from this artifact: Scry X."),
        )
}
