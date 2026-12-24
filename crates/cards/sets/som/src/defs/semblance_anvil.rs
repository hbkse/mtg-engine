use crate::ids::SEMBLANCE_ANVIL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Semblance Anvil: Imprint — When this artifact enters, you may exile a nonland card from your hand.
// Spells you cast that share a card type with the exiled card cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SEMBLANCE_ANVIL, "Semblance Anvil", "{3}")
        .with_ability(
            Ability::when_enters(Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand().with(Predicate::Not(Box::new(
                    Predicate::Type(vec![CardType::Land]),
                ))),
                min: 0,
                max: 1,
                destination: CardDestination::ExileWithSource,
                rest: RestDestination::Stay,
                together: vec![],
            })
            .with_text(
                "Imprint — When this artifact enters, you may exile a nonland card from your hand.",
            ),
        )
        .with_ability(Ability::Static(StaticAbility::cost_reduction_mana(
            ObjectFilter::spell().you_control().shares(
                SharedQuality::CardType,
                ObjectFilter::card_in_exile().exiled_with_source(),
            ),
            "{2}",
        )))
}
