use crate::helpers::*;
use crate::ids::NYLEA_KEEN_EYED;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Nylea, Keen-Eyed: Indestructible
// As long as your devotion to green is less than five, Nylea isn't a creature.
// Creature spells you cast cost {1} less to cast.
// {2}{G}: Reveal the top card of your library. If it's a creature card, put it into your hand. Otherwise, you may put it into your graveyard.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        NYLEA_KEEN_EYED,
        "Nylea, Keen-Eyed",
        "{3}{G}",
        &["God"],
        5,
        6,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Green], 5))
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Creature),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    },
                    Effect::ReturnToHand(top()),
                    Effect::Optional {
                        // Not milling (701.17a).
                        effect: Box::new(Effect::PutIntoGraveyard(top())),
                    },
                ),
            ]),
        )
        .with_text("{2}{G}: Reveal the top card of your library. If it's a creature card, put it into your hand. Otherwise, you may put it into your graveyard."),
    )
}
