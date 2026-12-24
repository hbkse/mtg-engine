use crate::helpers::*;
use crate::ids::UCHUULON;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Uchuulon: Uchuulon's power is equal to the number of Crabs, Oozes, and/or Horrors you control.
// Horrific Symbiosis — At the beginning of your end step, exile up to one target creature card from an opponent's graveyard. If you do, create a token that's a copy of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UCHUULON, "Uchuulon", "{3}{B}", &["Crab", "Ooze", "Horror"], 0, 4)
    .star_pt(true, false)
    // Each permanent once, whichever of the types it has.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Crab")
                    .subtype("Ooze")
                    .subtype("Horror"),
            ),
            toughness: Amount::Fixed(4),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .owned_by(ControllerFilter::Opponent),
                )
                .optional(),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exiled"),
                        n: 1,
                    },
                    token_copy(Objects::This, Default::default()),
                ),
            ]),
        )
        .with_text("Horrific Symbiosis — At the beginning of your end step, exile up to one target creature card from an opponent's graveyard. If you do, create a token that's a copy of this creature."),
    )
}
