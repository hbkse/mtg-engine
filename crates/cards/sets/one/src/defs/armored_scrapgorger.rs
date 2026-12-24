use crate::helpers::*;
use crate::ids::ARMORED_SCRAPGORGER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Armored Scrapgorger: This creature gets +3/+0 as long as it has three or more oil counters on it.
// {T}: Add one mana of any color.
// Whenever this creature becomes tapped, exile target card from a graveyard and put an oil counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORED_SCRAPGORGER,
        "Armored Scrapgorger",
        "{1}{G}",
        &["Phyrexian", "Beast"],
        0,
        3,
    )
    .with_ability(self_static(
        Condition::AmountAtLeast {
            amount: oil_on_this(),
            n: 3,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                put_counters(Objects::This, oil(), 1),
            ]),
        )
        .with_text("Whenever this creature becomes tapped, exile target card from a graveyard and put an oil counter on this creature."),
    )
}
