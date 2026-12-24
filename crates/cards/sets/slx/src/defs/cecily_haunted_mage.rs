use crate::helpers::*;
use crate::ids::CECILY_HAUNTED_MAGE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Cecily, Haunted Mage: Your maximum hand size is eleven.
// Whenever Cecily, Haunted Mage attacks, you draw a card and you lose 1 life. Then if you have eleven or more cards in your hand, you may cast an instant or sorcery spell from your hand without paying its mana cost.
// Partner—Friends forever (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CECILY_HAUNTED_MAGE, "Cecily, Haunted Mage", "{1}{U}{B}{R}", &["Human", "Wizard"], 3, 5)
        .legendary()
        .with_keywords(&[Keyword::Partner])
        .with_ability(Ability::Static(StaticAbility::MaximumHandSize(Amount::Fixed(11))))
        .with_ability(
            Ability::when_attacks(Effect::seq(vec![
                Effect::draw(1),
                lose(1, PlayerRef::Controller),
                Effect::when(
                    cards_in_hand_at_least(11),
                    // Rule 608.2g: cast while the ability resolves.
                    Effect::CastAnyNumber {
                        what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                        free: true,
                        play_lands: false,
                        spells: Some(ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery])),
                        max_total_mana_value: None,
                        exiled_instead_of_graveyard: false,
                        max: Some(1),
                    },
                ),
            ]))
            .with_text("Whenever Cecily, Haunted Mage attacks, you draw a card and you lose 1 life. Then if you have eleven or more cards in your hand, you may cast an instant or sorcery spell from your hand without paying its mana cost."),
        )
}
