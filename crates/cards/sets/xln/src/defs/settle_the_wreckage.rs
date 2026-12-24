use crate::ids::SETTLE_THE_WRECKAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Settle the Wreckage: Exile all attacking creatures target player controls. That player may search their library for that many basic land cards, put those cards onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SETTLE_THE_WRECKAGE, "Settle the Wreckage", "{2}{W}{W}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(
                ObjectFilter::creature().attacking().controlled_by_target(0),
            ))
            .named("exiled"),
            Effect::SetX(Amount::named("exiled")),
            Effect::ForEachPlayer {
                players: PlayerRef::Target(0),
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::Search {
                        shuffle: true,
                        filter: ObjectFilter::basic_land_card_in_library(),
                        max: Amount::X,
                        together: vec![],
                        destination: CardDestination::BattlefieldTapped,
                    }),
                }),
            },
        ]),
    )
}
