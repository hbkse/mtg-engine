use crate::helpers::*;
use crate::ids::SIDISI_REGENT_OF_THE_MIRE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sidisi, Regent of the Mire: {T}, Sacrifice a creature you control with mana value X other than Sidisi: Return target creature card with mana value X plus 1 from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIDISI_REGENT_OF_THE_MIRE,
        "Sidisi, Regent of the Mire",
        "{1}{B}",
        &["Zombie", "Snake", "Warlock"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            // Rule 107.3a: X is announced as it's activated; the sacrificed
            // creature and the target are judged with it (602.2b).
            ..ActivatedAbility::new(
                vec![
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        creatures_you_control()
                            .other()
                            .mana_value_amount(Amount::X),
                    ),
                ],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .you_control()
                        .mana_value_amount(Amount::Plus(Box::new(Amount::X), 1)),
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
        })
        .with_text("{T}, Sacrifice a creature you control with mana value X other than Sidisi: Return target creature card with mana value X plus 1 from your graveyard to the battlefield. Activate only as a sorcery."),
    )
}
