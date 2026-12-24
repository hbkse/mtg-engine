use crate::helpers::*;
use crate::ids::NISSAS_DEFEAT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Nissa's Defeat: Destroy target Forest, green enchantment, or green planeswalker. If that permanent was a Nissa planeswalker, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NISSAS_DEFEAT, "Nissa's Defeat", "{2}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().subtype("Forest"),
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .color(Color::Green),
            planeswalker().color(Color::Green),
        ]))],
        Effect::seq(vec![
            // Rule 608.2h: judged as it last existed.
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: planeswalker().subtype("Nissa"),
                },
                Effect::draw(1),
            ),
            Effect::Destroy(Objects::Target(0)),
        ]),
    )
}
