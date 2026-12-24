use crate::helpers::*;
use crate::ids::MOIRA_URBORG_HAUNT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Moira, Urborg Haunt: Menace
// Whenever Moira deals combat damage to a player, return to the battlefield target creature card in your graveyard that was put there from the battlefield this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOIRA_URBORG_HAUNT,
        "Moira, Urborg Haunt",
        "{2}{B}",
        &["Spirit", "Wizard"],
        3,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().put_into_graveyard_from_battlefield_this_turn(),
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
        .with_text("Whenever Moira deals combat damage to a player, return to the battlefield target creature card in your graveyard that was put there from the battlefield this turn."),
    )
}
