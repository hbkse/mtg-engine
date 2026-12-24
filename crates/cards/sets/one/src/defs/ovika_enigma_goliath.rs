use crate::helpers::*;
use crate::ids::OVIKA_ENIGMA_GOLIATH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Ovika, Enigma Goliath: Flying. Ward—{3}, Pay 3 life. Whenever you cast a noncreature spell, create X 1/1 red Phyrexian Goblin creature tokens, where X is the mana value of that spell. They gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVIKA_ENIGMA_GOLIATH,
        "Ovika, Enigma Goliath",
        "{5}{U}{R}",
        &["Phyrexian", "Nightmare"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::ward("{3}", 3))
    .with_ability(Ability::triggered(
        Trigger::you_cast(ObjectFilter::spell().not_type(Creature)),
        vec![],
        Effect::seq(vec![
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("fdn", token_ids::PHYREXIAN_GOBLIN)),
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                },
                tapped: false,
                counters: vec![],
                attached_to: None,
            }.named("created"),
            Effect::gain_keyword(Objects::named("created"), Haste),
        ]),
    ).with_text("Whenever you cast a noncreature spell, create X 1/1 red Phyrexian Goblin creature tokens, where X is the mana value of that spell. They gain haste until end of turn."))
}
