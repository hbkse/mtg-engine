use crate::helpers::*;
use crate::ids::RIN_AND_SERI_INSEPARABLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rin and Seri, Inseparable: Whenever you cast a Dog spell, create a 1/1 green Cat creature token.
// Whenever you cast a Cat spell, create a 1/1 white Dog creature token.
// {R}{G}{W}, {T}: Rin and Seri deals damage to any target equal to the number of Dogs you control. You gain life equal to the number of Cats you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIN_AND_SERI_INSEPARABLE,
        "Rin and Seri, Inseparable",
        "{1}{R}{G}{W}",
        &["Dog", "Cat"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Dog")),
            vec![],
            Effect::create_tokens(token("m21", token_ids::CAT_1_1_GREEN), 1),
        )
        .with_text("Whenever you cast a Dog spell, create a 1/1 green Cat creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Cat")),
            vec![],
            Effect::create_tokens(token("m21", token_ids::DOG_1_1_WHITE), 1),
        )
        .with_text("Whenever you cast a Cat spell, create a 1/1 white Dog creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}{G}{W}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: count(ObjectFilter::permanent().subtype("Dog").you_control()),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: count(ObjectFilter::permanent().subtype("Cat").you_control()),
                },
            ]),
        )
        .with_text("{R}{G}{W}, {T}: Rin and Seri deals damage to any target equal to the number of Dogs you control. You gain life equal to the number of Cats you control."),
    )
}
