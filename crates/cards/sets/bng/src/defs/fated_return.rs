use crate::helpers::*;
use crate::ids::FATED_RETURN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fated Return: Put target creature card from a graveyard onto the battlefield under your control. It gains indestructible. If it's your turn, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATED_RETURN, "Fated Return", "{4}{B}{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .for_any_player()
                .with_type(CardType::Creature),
        )],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            }
            .named("entered"),
            // No duration (611.2a): it lasts while the creature stays.
            gains_keyword_indefinitely(Objects::named("entered"), Keyword::Indestructible),
            Effect::when(Condition::YourTurn, Effect::scry(2)),
        ]),
    )
}
