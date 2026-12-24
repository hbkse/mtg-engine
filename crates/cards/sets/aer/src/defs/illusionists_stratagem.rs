use crate::ids::ILLUSIONISTS_STRATAGEM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Illusionist's Stratagem: Exile up to two target creatures you control, then return those cards to the battlefield under their owner's control.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ILLUSIONISTS_STRATAGEM, "Illusionist's Stratagem", "{3}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().you_control()).up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::exile(Objects::EachTarget).named("exiled"),
            // Rule 400.7: the returned cards are new objects.
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            Effect::draw(1),
        ]),
    )
}
