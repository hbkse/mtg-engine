use crate::ids::AURA_FINESSE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aura Finesse: Attach target Aura you control to target creature.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AURA_FINESSE, "Aura Finesse", "{U}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().subtype("Aura").you_control()),
            TargetSpec::creature().separate_word(),
        ],
        Effect::seq(vec![
            Effect::Attach {
                what: Objects::Target(0),
                to: Objects::Target(1),
            },
            Effect::draw(1),
        ]),
    )
}
