use crate::ids::TAM_OBSERVANT_SEQUENCER_DEEP_SIGHT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tam, Observant Sequencer: Landfall — Whenever a land you control enters, Tam becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Deep Sight: You draw a card and gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAM_OBSERVANT_SEQUENCER_DEEP_SIGHT,
        "Tam, Observant Sequencer",
        "{2}{G}{U}",
        &["Gorgon", "Wizard"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().with_type(Land).you_control()),
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("Landfall — Whenever a land you control enters, Tam becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(TAM_OBSERVANT_SEQUENCER_DEEP_SIGHT, "Deep Sight", "{G}{U}").spell(
            vec![],
            Effect::seq(vec![Effect::draw(1), Effect::gain_life(1)]),
        ),
    )
}
