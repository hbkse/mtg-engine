use crate::helpers::*;
use crate::ids::JACKDAW_SAVIOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Jackdaw Savior: Flying
// Whenever this creature or another creature you control with flying dies, return another target creature card with lesser mana value from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JACKDAW_SAVIOR,
        "Jackdaw Savior",
        "{2}{W}",
        &["Bird", "Cleric"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            // "With flying" qualifies only "another creature": this creature
            // triggers it with or without flying.
            Trigger::dies(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                creatures_you_control().with_keyword(Keyword::Flying),
            ])),
            // Rule 603.3d.
            vec![TargetSpec::object(
                creature_card_in_your_graveyard()
                    .with(Predicate::Not(Box::new(Predicate::Is(Objects::Triggering))))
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
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("Whenever this creature or another creature you control with flying dies, return another target creature card with lesser mana value from your graveyard to the battlefield."),
    )
}
