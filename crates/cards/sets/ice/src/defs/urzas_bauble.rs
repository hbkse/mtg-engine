use crate::ids::URZAS_BAUBLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Urza's Bauble: {T}, Sacrifice this artifact: Look at a card at random in target player's hand. You draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(URZAS_BAUBLE, "Urza's Bauble", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChooseAtRandom {
                    among: Objects::Matching(
                        ObjectFilter::card_in_hand()
                            .controlled_by(ControllerFilter::TargetPlayer(0)),
                    ),
                    filter: ObjectFilter::card_in_hand(),
                    count: 1,
                }.named("chosen"),
                Effect::LookAt {
                    what: Objects::named("chosen"),
                    player: PlayerRef::Controller,
                },
                Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(1)),
            ]),
        )
        .with_text("{T}, Sacrifice this artifact: Look at a card at random in target player's hand. You draw a card at the beginning of the next turn's upkeep."),
    )
}
