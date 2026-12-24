use crate::helpers::*;
use crate::ids::SARKHAN_FIREBLOOD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Sarkhan, Fireblood: +1: You may discard a card. If you do, draw a card.
// +1: Add two mana in any combination of colors. Spend this mana only to cast Dragon spells.
// −7: Create four 5/5 red Dragon creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        SARKHAN_FIREBLOOD,
        "Sarkhan, Fireblood",
        "{1}{R}{R}",
        "Sarkhan",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("+1: You may discard a card. If you do, draw a card."),
    )
    .with_ability(
        // Rule 605.1a: a loyalty ability is never a mana ability, so this
        // one uses the stack.
        Ability::loyalty(
            1,
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::any_combination(Amount::Fixed(2)),
                // Rule 106.6: a restriction on spending it.
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell().subtype("Dragon")),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        )
        .with_text("+1: Add two mana in any combination of colors. Spend this mana only to cast Dragon spells."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::create_tokens(token("m19", token_ids::DRAGON_5_5_RED), 4),
        )
        .with_text("−7: Create four 5/5 red Dragon creature tokens with flying."),
    )
}
