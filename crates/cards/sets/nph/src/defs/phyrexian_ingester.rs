use crate::ids::PHYREXIAN_INGESTER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Phyrexian Ingester: Imprint — When this creature enters, you may exile target nontoken creature.
// This creature gets +X/+Y, where X is the exiled creature card's power and Y is its toughness.
pub fn card() -> CardDefinition {
    let of_exiled = |what: Quantity| Amount::Quantity {
        of: Objects::ExiledWithThis,
        what,
    };
    CardDefinition::creature(
        PHYREXIAN_INGESTER,
        "Phyrexian Ingester",
        "{6}{U}",
        &["Phyrexian", "Beast"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().token(false))],
            Effect::Optional {
                effect: Box::new(Effect::ExileWithSource(Objects::Target(0))),
            },
        )
        .with_text("Imprint — When this creature enters, you may exile target nontoken creature."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::at_least_zero(of_exiled(Quantity::Power)),
        toughness: Amount::at_least_zero(of_exiled(Quantity::Toughness)),
    }))
}
