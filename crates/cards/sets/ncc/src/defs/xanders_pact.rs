use crate::ids::XANDERS_PACT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};

// Xander's Pact: Casualty 2 (As you cast this spell, you may sacrifice a creature with power 2 or greater. When you do, copy this spell.)
// Each opponent exiles the top card of their library. You may cast spells from among those cards this turn. If you cast a spell this way, pay life equal to that spell's mana value rather than pay its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(XANDERS_PACT, "Xander's Pact", "{4}{B}{B}")
        .with_ability(Ability::casualty(2))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::EachOpponent,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: true,
                    // Rule 118.9: an alternative cost.
                    terms: PlayTerms {
                        life_for_mana_value: true,
                        ..Default::default()
                    },
                },
            ]),
        )
}
