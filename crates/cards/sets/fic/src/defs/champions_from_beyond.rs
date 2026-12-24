use crate::helpers::*;
use crate::ids::CHAMPIONS_FROM_BEYOND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};

// Champions from Beyond: When this enchantment enters, create X 1/1 colorless Hero creature tokens.
// Light Party — Whenever you attack with four or more creatures, scry 2, then draw a card.
// Full Party — Whenever you attack with eight or more creatures, those creatures get +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        CHAMPIONS_FROM_BEYOND,
        "Champions from Beyond",
        "{X}{W}{W}",
    )
    .with_ability(
        // Rule 107.3m: X is the X paid for the spell it was.
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("fic", token_ids::HERO_1_1_COLORLESS),
            Amount::X,
        ))
        .with_text("When this enchantment enters, create X 1/1 colorless Hero creature tokens."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 4),
            vec![],
            Effect::seq(vec![Effect::scry(2), Effect::draw(1)]),
        )
        .with_text("Light Party — Whenever you attack with four or more creatures, scry 2, then draw a card."),
    )
    .with_ability(
        // Rules 508.3d / 603.2c: one trigger for the declaration, "those
        // creatures" being the ones declared.
        Ability::triggered_if(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked).object(creatures_you_control()),
            ),
            Condition::AmountAtLeast {
                amount: Amount::EventAmount,
                n: 8,
            },
            vec![],
            Effect::Pump {
                what: Objects::named("them"),
                power: Amount::Fixed(4),
                toughness: Amount::Fixed(4),
            },
        )
        .with_text("Full Party — Whenever you attack with eight or more creatures, those creatures get +4/+4 until end of turn."),
    )
}
