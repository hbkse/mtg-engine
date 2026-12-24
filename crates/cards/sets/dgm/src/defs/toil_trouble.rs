use crate::helpers::*;
use crate::ids::TOIL_TROUBLE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Toil // Trouble
// Toil ({2}{B}, Sorcery): Target player draws two cards and loses 2 life.
// Trouble ({2}{R}, Sorcery): Trouble deals damage to target player equal to the number of cards in that player's hand.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = TOIL_TROUBLE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Toil", "{2}{B}").spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
                lose(2, PlayerRef::Target(0)),
            ]),
        ),
        CardDefinition::sorcery(id, "Trouble", "{2}{R}")
            .spell(
                vec![TargetSpec::player()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: count(
                        ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0)),
                    ),
                },
            )
            .with_keywords(&[Keyword::Fuse]),
    )
}
