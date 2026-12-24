use crate::ids::WALKING_ATLAS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Walking Atlas: {T}: You may put a land card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALKING_ATLAS, "Walking Atlas", "{2}", &["Construct"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("{T}: You may put a land card from your hand onto the battlefield."),
        )
}
