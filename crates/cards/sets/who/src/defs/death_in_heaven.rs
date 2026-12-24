use crate::ids::DEATH_IN_HEAVEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Death in Heaven: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Target player mills two cards, then exiles their graveyard.
// III — Put all creature cards exiled with this enchantment onto the battlefield face down under your control. They're 2/2 Cyberman artifact creatures.
pub fn card() -> CardDefinition {
    CardDefinition::saga(DEATH_IN_HEAVEN, "Death in Heaven", "{3}{B}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(2),
                    },
                    Effect::ExileWithSource(Objects::Matching(
                        ObjectFilter::card_in_graveyard().controlled_by_target(0),
                    )),
                ]),
            )
            .with_text("I, II — Target player mills two cards, then exiles their graveyard."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                // Rule 708.2.
                Effect::PutOntoBattlefieldFaceDown {
                    what: Objects::Matching(
                        ObjectFilter::card_in_exile()
                            .with_type(CardType::Creature)
                            .exiled_with_source(),
                    ),
                    face_down: FaceDown::stated_artifact(2, 2, Some("Cyberman")),
                    under: None,
                    tapped: false,
                },
            )
            .with_text("III — Put all creature cards exiled with this enchantment onto the battlefield face down under your control. They're 2/2 Cyberman artifact creatures."),
        )
}
