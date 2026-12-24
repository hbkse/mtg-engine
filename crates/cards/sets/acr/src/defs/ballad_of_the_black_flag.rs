use crate::helpers::*;
use crate::ids::BALLAD_OF_THE_BLACK_FLAG;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ballad of the Black Flag: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I, II, III — Mill three cards. You may put a historic card from among them into your hand. (Artifacts, legendaries, and Sagas are historic.)
// IV — Historic spells you cast this turn cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        BALLAD_OF_THE_BLACK_FLAG,
        "Ballad of the Black Flag",
        "{1}{U}{U}",
    )
    .with_ability(
        Ability::chapter(
            &[1, 2, 3],
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                }
                .named("milled"),
                Effect::ChooseCards {
                    together: vec![],
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: ObjectFilter::in_zone(FilterZone::Any).historic(),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                },
            ]),
        )
        .with_text("I, II, III — Mill three cards. You may put a historic card from among them into your hand. (Artifacts, legendaries, and Sagas are historic.)"),
    )
    .with_ability(
        Ability::chapter(
            &[4],
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CostReduction {
                spells: ObjectFilter::spell().historic(),
                amount: 2,
                per: None,
            })]),
        )
        .with_text("IV — Historic spells you cast this turn cost {2} less to cast."),
    )
}
