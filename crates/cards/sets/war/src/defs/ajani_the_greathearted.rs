use crate::helpers::*;
use crate::ids::AJANI_THE_GREATHEARTED;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Ajani, the Greathearted: Creatures you control have vigilance.
// +1: You gain 3 life.
// −2: Put a +1/+1 counter on each creature you control and a loyalty counter on each other planeswalker you control.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        AJANI_THE_GREATHEARTED,
        "Ajani, the Greathearted",
        "{2}{G}{W}",
        "Ajani",
        5,
    )
    .legendary()
    .with_ability(Ability::grant(creatures_you_control(), Keyword::Vigilance))
    .with_ability(
        Ability::loyalty(1, vec![], Effect::gain_life(3)).with_text("+1: You gain 3 life."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::Matching(creatures_you_control())),
                put_counters(
                    Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Planeswalker)
                            .you_control()
                            .other(),
                    ),
                    CounterKind::Loyalty,
                    1,
                ),
            ]),
        )
        .with_text("−2: Put a +1/+1 counter on each creature you control and a loyalty counter on each other planeswalker you control."),
    )
}
