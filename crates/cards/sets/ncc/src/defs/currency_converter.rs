use crate::helpers::*;
use crate::ids::CURRENCY_CONVERTER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Currency Converter: Whenever you discard a card, you may exile that card from your graveyard.
// {2}, {T}: Draw a card, then discard a card.
// {T}: Put a card exiled with this artifact into its owner's graveyard. If it's a land card, create a Treasure token. If it's a nonland card, create a 2/2 black Rogue creature token.
pub fn card() -> CardDefinition {
    let discarded = || ObjectFilter::card_in_graveyard().with(Predicate::Is(Objects::Triggering));
    CardDefinition::artifact(CURRENCY_CONVERTER, "Currency Converter", "{1}")
        .with_ability(
            Ability::triggered(
                Trigger::discards(Who::You),
                vec![],
                Effect::when(
                    // "From your graveyard": a card discarded elsewhere, or
                    // gone since, can't be exiled this way (400.7).
                    Condition::AmountAtLeast { amount: count(discarded()), n: 1 },
                    Effect::Optional {
                        effect: Box::new(Effect::ExileWithSource(Objects::Matching(discarded()))),
                    },
                ),
            )
            .with_text("Whenever you discard a card, you may exile that card from your graveyard."),
        )
        .with_ability(
            Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], loot())
                .with_text("{2}, {T}: Draw a card, then discard a card."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::seq(vec![
                    // Rule 607.2a: a card its first ability exiled.
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_exile().exiled_with_source(),
                        1,
                    )
                    .named("chosen"),
                    Effect::PutIntoGraveyard(Objects::named("chosen")).named("put away"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("put away"),
                            n: 1,
                        },
                        Effect::if_else(
                            Condition::Matches {
                                what: Objects::named("put away"),
                                filter: ObjectFilter::in_zone(FilterZone::Any)
                                    .with_type(CardType::Land),
                            },
                            Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
                            Effect::create_tokens(token("snc", token_ids::ROGUE), 1),
                        ),
                    ),
                ]),
            )
            .with_text("{T}: Put a card exiled with this artifact into its owner's graveyard. If it's a land card, create a Treasure token. If it's a nonland card, create a 2/2 black Rogue creature token."),
        )
}
