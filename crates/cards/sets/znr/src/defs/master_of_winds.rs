use crate::helpers::*;
use crate::ids::MASTER_OF_WINDS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Master of Winds: Flying
// When this creature enters, draw two cards, then discard a card.
// Whenever you cast an instant, sorcery, or Wizard spell, you may have this creature's base power and toughness become 4/1 or 1/4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_OF_WINDS,
        "Master of Winds",
        "{2}{U}{U}",
        &["Sphinx", "Wizard"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(2),
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(Amount::Fixed(1)),
            },
        ]))
        .with_text("When this creature enters, draw two cards, then discard a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_of(vec![
                    instant_or_sorcery_spell(),
                    ObjectFilter::spell().subtype("Wizard"),
                ]),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::set_base_power_toughness(
                        Objects::This,
                        Amount::Fixed(4),
                        Amount::Fixed(1),
                        true,
                    ).worded("4/1"),
                    Effect::set_base_power_toughness(
                        Objects::This,
                        Amount::Fixed(1),
                        Amount::Fixed(4),
                        true,
                    ).worded("1/4"),
                ])),
            },
        )
        .with_text("Whenever you cast an instant, sorcery, or Wizard spell, you may have this creature's base power and toughness become 4/1 or 1/4 until end of turn."),
    )
}
