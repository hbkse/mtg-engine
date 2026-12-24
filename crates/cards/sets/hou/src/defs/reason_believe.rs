use crate::ids::REASON_BELIEVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Reason // Believe
// Reason ({U}, Sorcery): Scry 3.
// Believe ({4}{G}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Look at the top card of your library. You may put it onto the battlefield if it's a creature card. If you don't, put it into your hand.
pub fn card() -> CardDefinition {
    let id = REASON_BELIEVE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Reason", "{U}").spell(vec![], Effect::scry(3)),
        CardDefinition::sorcery(id, "Believe", "{4}{G}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(1),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Hand,
                    together: vec![],
                },
            ),
    )
}
