use crate::ids::JOINT_EXPLORATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Joint Exploration: Kicker {G} (You may pay an additional {G} as you cast this spell.)
// Scry 2, then draw a card. If this spell was kicked, you may put a land card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(JOINT_EXPLORATION, "Joint Exploration", "{1}{U}")
        .with_ability(Ability::kicker("{G}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::scry(2),
                Effect::draw(1),
                Effect::when(
                    Condition::Kicked,
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand()
                            .you_own()
                            .with_type(CardType::Land),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ),
            ]),
        )
}
