use crate::helpers::*;
use crate::ids::STONE_GIANT;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stone Giant: {T}: Target creature you control with toughness less than this creature's power gains flying until end of turn. Destroy that creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STONE_GIANT, "Stone Giant", "{2}{R}{R}", &["Giant"], 3, 4).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .you_control()
                    .max_toughness_amount(Amount::Plus(
                        Box::new(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        }),
                        -1,
                    )),
            )],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Flying),
                // Rule 603.7c: "that creature" is fixed as target 0.
                at_next_end_step(Effect::Destroy(Objects::Target(0))),
            ]),
        )
        .with_text("{T}: Target creature you control with toughness less than this creature's power gains flying until end of turn. Destroy that creature at the beginning of the next end step."),
    )
}
