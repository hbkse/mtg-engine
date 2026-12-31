use crate::helpers::this_or;
use crate::ids::ORAH_SKYCLAVE_HIEROPHANT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Orah, Skyclave Hierophant: Lifelink
// Whenever Orah or another Cleric you control dies, return target Cleric card with lesser mana value from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORAH_SKYCLAVE_HIEROPHANT,
        "Orah, Skyclave Hierophant",
        "{2}{W}{B}",
        &["Kor", "Cleric"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::dies(this_or(ObjectFilter::permanent().you_control().subtype("Cleric"))),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_control()
                    .subtype("Cleric")
                    .max_mana_value_amount(Amount::Minus(
                        Box::new(Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::ManaValue,
                        }),
                        Box::new(Amount::Fixed(1)),
                    )),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("Whenever Orah or another Cleric you control dies, return target Cleric card with lesser mana value from your graveyard to the battlefield."),
    )
}
