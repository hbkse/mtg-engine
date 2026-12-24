use crate::ids::SPELLBOUND_DRAGON;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Spellbound Dragon: Flying
// Whenever this creature attacks, draw a card, then discard a card. This creature gets +X/+0 until end of turn, where X is the discarded card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPELLBOUND_DRAGON, "Spellbound Dragon", "{3}{U}{R}", &["Dragon"], 3, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            mtg_engine_core::ability::Ability::when_attacks(mtg_engine_core::effect::Effect::seq(vec![
                mtg_engine_core::effect::Effect::draw(1),
                mtg_engine_core::effect::Effect::Discard {
                    player: mtg_engine_core::effect::PlayerRef::Controller,
                    count: Some(mtg_engine_core::effect::Amount::Fixed(1)),
                }.named("discarded"),
                mtg_engine_core::effect::Effect::Pump {
                    what: mtg_engine_core::effect::Objects::This,
                    power: mtg_engine_core::effect::Amount::Aggregate {
                        over: mtg_engine_core::effect::Objects::named("discarded"),
                        what: mtg_engine_core::effect::Aggregate::TotalManaValue,
                    },
                    toughness: mtg_engine_core::effect::Amount::Fixed(0),
                },
            ]))
            .with_text("Whenever this creature attacks, draw a card, then discard a card. This creature gets +X/+0 until end of turn, where X is the discarded card's mana value."),
        )
}
