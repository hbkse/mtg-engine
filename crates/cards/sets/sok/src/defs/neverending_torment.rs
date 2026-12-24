use crate::helpers::*;
use crate::ids::NEVERENDING_TORMENT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Neverending Torment: Search target player's library for X cards, where X is the number of cards in your hand, and exile them. Then that player shuffles.
// Epic (For the rest of the game, you can't cast spells. At the beginning of each of your upkeeps, copy this spell except for its epic ability. You may choose a new target for the copy.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NEVERENDING_TORMENT, "Neverending Torment", "{4}{B}{B}")
        .with_keywords(&[Keyword::Epic])
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library()
                        .owned_by(ControllerFilter::TargetPlayer(0)),
                    count: cards_in_your_hand(),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("found"),
                Effect::exile(Objects::named("found")),
                Effect::Shuffle {
                    player: PlayerRef::Target(0),
                },
            ]),
        )
}
