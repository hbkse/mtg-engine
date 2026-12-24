use crate::helpers::*;
use crate::ids::ANGELIC_ABERRATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::Predicate;

// Angelic Aberration: Devoid (This card has no color.)
// Flying, vigilance
// When this creature enters, sacrifice any number of creatures each with base power or toughness 1 or less. Create that many 4/4 colorless Eldrazi Angel creature tokens with flying and vigilance.
pub fn card() -> CardDefinition {
    // Rule 208.4b: its base power (or toughness) isn't 2 or more.
    let one_or_less = |what| {
        let two_or_more = Predicate::AmountForItAtLeast {
            amount: Box::new(Amount::Quantity {
                of: Objects::Affected,
                what,
            }),
            min: 2,
        };
        creatures_you_control().with(Predicate::Not(Box::new(two_or_more)))
    };
    CardDefinition::creature(
        ANGELIC_ABERRATION,
        "Angelic Aberration",
        "{5}{W}",
        &["Eldrazi", "Angel"],
        4,
        4,
    )
    .devoid()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_any_number(
                PlayerRef::Controller,
                creatures_you_control().any_of(vec![
                    one_or_less(Quantity::BasePower),
                    one_or_less(Quantity::BaseToughness),
                ]),
            )
            .named("chosen"),
            Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("m3c", token_ids::ELDRAZI_ANGEL),
                Amount::named("sacrificed"),
            ),
        ]))
        .with_text("When this creature enters, sacrifice any number of creatures each with base power or toughness 1 or less. Create that many 4/4 colorless Eldrazi Angel creature tokens with flying and vigilance."),
    )
}
