use crate::helpers::*;
use crate::ids::PHENAX_GOD_OF_DECEPTION;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Phenax, God of Deception: Indestructible
// As long as your devotion to blue and black is less than seven, Phenax isn't a creature.
// Creatures you control have "{T}: Target player mills X cards, where X is this creature's toughness."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHENAX_GOD_OF_DECEPTION,
        "Phenax, God of Deception",
        "{3}{U}{B}",
        &["God"],
        4,
        7,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Indestructible])
    .with_ability(god(vec![Color::Blue, Color::Black], 7))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Toughness,
                    },
                },
            )
            .with_text("{T}: Target player mills X cards, where X is this creature's toughness."),
        ),
    }))
}
