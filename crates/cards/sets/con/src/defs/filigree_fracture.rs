use crate::ids::FILIGREE_FRACTURE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Filigree Fracture: Destroy target artifact or enchantment. If that permanent was blue or black, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FILIGREE_FRACTURE, "Filigree Fracture", "{2}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
        )],
        Effect::seq(vec![
            // Rule 608.2h: judged as it last existed.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::permanent().any_of(vec![
                        ObjectFilter::permanent().color(Color::Blue),
                        ObjectFilter::permanent().color(Color::Black),
                    ]),
                },
                Effect::draw(1),
            ),
            Effect::Destroy(Objects::Target(0)),
        ]),
    )
}
