use crate::helpers::*;
use crate::ids::PROTOTYPE_PORTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Prototype Portal: Imprint — When this artifact enters, you may exile an artifact card from your hand.
// {X}, {T}: Create a token that's a copy of the exiled card. X is the mana value of that card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PROTOTYPE_PORTAL, "Prototype Portal", "{4}")
        .with_ability(
            Ability::when_enters(Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with_type(CardType::Artifact),
                min: 0,
                max: 1,
                destination: CardDestination::ExileWithSource,
                rest: RestDestination::Stay,
                together: vec![],
            })
            .with_text("Imprint — When this artifact enters, you may exile an artifact card from your hand."),
        )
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
