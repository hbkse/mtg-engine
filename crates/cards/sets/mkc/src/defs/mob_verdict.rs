use crate::ids::MOB_VERDICT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOB_VERDICT, "Mob Verdict", "{2}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::vote_for_player(PlayerRef::EachOtherThanThatPlayer).secretly(),
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::Repeat {
                    times: Amount::votes_for_player(PlayerRef::ThatPlayer),
                    effect: Box::new(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Several(vec![
                            DamageTo::Players(PlayerRef::ThatPlayer),
                            DamageTo::Each(
                                ObjectFilter::creature()
                                    .controlled_by(ControllerFilter::ThatPlayer),
                            ),
                        ]),
                        amount: Amount::Fixed(2),
                    }),
                }),
            },
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::votes_for_player(PlayerRef::Controller),
            },
        ]),
    )
}
