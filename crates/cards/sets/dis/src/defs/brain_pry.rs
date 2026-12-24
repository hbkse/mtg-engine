use crate::ids::BRAIN_PRY;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brain Pry: Choose a nonland card name. Target player reveals their hand. That player discards a card with that name. If they can't, you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BRAIN_PRY, "Brain Pry", "{1}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::ChooseCardName(EnterChoiceKind::NonlandCardName),
            Effect::Reveal(Objects::Matching(
                ObjectFilter::card_in_hand()
                    .owned_by(mtg_engine_core::target::ControllerFilter::TargetPlayer(0)),
            )),
            // That player chooses which card with that name to discard.
            Effect::ChooseCards {
                chooser: PlayerRef::Target(0),
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().chosen_name(),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::when(
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::named("taken"),
                    n: 1,
                })),
                Effect::draw(1),
            ),
        ]),
    )
}
