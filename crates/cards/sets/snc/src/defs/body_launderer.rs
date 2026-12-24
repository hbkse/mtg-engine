use crate::helpers::*;
use crate::ids::BODY_LAUNDERER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{Predicate, TargetSpec};

// Body Launderer: Deathtouch
// Whenever another nontoken creature you control dies, this creature connives.
// When this creature dies, return another target non-Rogue creature card with equal or lesser power from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BODY_LAUNDERER,
        "Body Launderer",
        "{2}{B}{B}",
        &["Ogre", "Rogue"],
        3,
        3,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other().token(false)),
            vec![],
            Effect::connive(),
        )
        .with_text("Whenever another nontoken creature you control dies, this creature connives."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            // Rule 603.3d: its power as it last existed.
            vec![TargetSpec::object(
                creature_card_in_your_graveyard()
                    .not_subtype("Rogue")
                    .with(Predicate::Not(Box::new(Predicate::Is(Objects::Triggering))))
                    .max_power_amount(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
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
        .with_text("When this creature dies, return another target non-Rogue creature card with equal or lesser power from your graveyard to the battlefield."),
    )
}
