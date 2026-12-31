use crate::ids::SIRENS_RUSE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Siren's Ruse: Exile target creature you control, then return that card to the battlefield under its owner's control. If a Pirate was exiled this way, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SIRENS_RUSE, "Siren's Ruse", "{1}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().you_control())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            // Rule 400.7: the returned card is a new object.
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            // Oracle order: exile, return, then draw. Condition::Matches reads
            // last-known information, so a token or a returned copy still
            // counts as the Pirate it was when exiled.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().subtype("Pirate"),
                },
                Effect::draw(1),
            ),
        ]),
    )
}
