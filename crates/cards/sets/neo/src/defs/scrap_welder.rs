use crate::ids::SCRAP_WELDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scrap Welder: {T}, Sacrifice an artifact with mana value X: Return target artifact card with mana value less than X from your graveyard to the battlefield. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCRAP_WELDER,
        "Scrap Welder",
        "{2}{R}",
        &["Goblin", "Artificer"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                // Rule 107.3a: X is announced as the ability is activated.
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .mana_value_amount(Amount::X),
                ),
            ],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .max_mana_value_amount(Amount::Plus(Box::new(Amount::X), -1)),
            )],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }.named("entered"),
                Effect::gain_keyword(Objects::named("entered"), mtg_engine_core::ability::Keyword::Haste),
            ]),
        )
        .with_text("{T}, Sacrifice an artifact with mana value X: Return target artifact card with mana value less than X from your graveyard to the battlefield. It gains haste until end of turn."),
    )
}
