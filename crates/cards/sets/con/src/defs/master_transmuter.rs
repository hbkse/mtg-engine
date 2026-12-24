use crate::helpers::*;
use crate::ids::MASTER_TRANSMUTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Master Transmuter: {U}, {T}, Return an artifact you control to its owner's hand: You may put an artifact card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MASTER_TRANSMUTER, "Master Transmuter", "{3}{U}", &["Human", "Artificer"], 1, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{U}"),
                    Cost::Tap,
                    Cost::return_permanent(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control(),
                    ),
                ],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Artifact),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("{U}, {T}, Return an artifact you control to its owner's hand: You may put an artifact card from your hand onto the battlefield."),
        )
}
