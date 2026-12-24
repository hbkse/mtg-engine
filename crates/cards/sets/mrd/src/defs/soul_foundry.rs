use crate::helpers::*;
use crate::ids::SOUL_FOUNDRY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::ActivatedAbility;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::ObjectFilter;

// Soul Foundry: Imprint — When this artifact enters, you may exile a creature card from your hand.
// {X}, {T}: Create a token that's a copy of the exiled card. X is the mana value of that card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SOUL_FOUNDRY, "Soul Foundry", "{4}")
.with_ability(Ability::when_enters(imprint_from_hand(ObjectFilter::card_in_hand().with_type(CardType::Creature))).with_text("Imprint — When this artifact enters, you may exile a creature card from your hand."))
.with_ability(
            Ability::Activated(ActivatedAbility {
                // Rule 107.3c: X is defined by the text, not chosen.
                x_is: Some(Amount::Quantity {
                    of: Objects::ExiledWithThis,
                    what: Quantity::ManaValue,
                }),
                // Rule 107.3c: with no card exiled, X is undefined and
                // can't be paid, so the ability can't be activated.
                condition: Some(Condition::AmountAtLeast {
                    amount: count(ObjectFilter::card_in_exile().exiled_with_source()),
                    n: 1,
                }),
                ..ActivatedAbility::new(
                    vec![Cost::Mana(cost("{X}")), Cost::Tap],
                    vec![],
                    token_copy(Objects::ExiledWithThis, Default::default()),
                )
            })
            .with_text("{X}, {T}: Create a token that's a copy of the exiled card. X is the mana value of that card."),
        )
}
